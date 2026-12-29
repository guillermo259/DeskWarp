use serde::Serialize;
use std::sync::OnceLock;
use std::time::Duration;
use url::Url;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SiteMetadata {
    pub title: Option<String>,
    pub icon_url: Option<String>,
    pub site_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

const BROWSER_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 \
    (KHTML, like Gecko) Chrome/124.0 Safari/537.36";
const SIMPLE_USER_AGENT: &str = "Mozilla/5.0 DeskWarp/0.1";
const MAX_HEAD_BYTES: usize = 400_000;

pub(crate) fn http_client() -> Result<&'static reqwest::Client, String> {
    static CLIENT: OnceLock<Result<reqwest::Client, String>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .timeout(Duration::from_secs(8))
                .redirect(reqwest::redirect::Policy::limited(5))
                .pool_max_idle_per_host(1)
                .pool_idle_timeout(Duration::from_secs(15))
                .user_agent(SIMPLE_USER_AGENT)
                .build()
                .map_err(|_| "No se pudo preparar la conexión.".to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

async fn read_head(mut response: reqwest::Response) -> Result<String, String> {
    let encoding = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<mime::Mime>().ok())
        .and_then(|mime| {
            encoding_rs::Encoding::for_label(mime.get_param(mime::CHARSET)?.as_str().as_bytes())
        })
        .unwrap_or(encoding_rs::UTF_8);
    let mut bytes = Vec::new();
    const END: &[u8] = b"</head>";
    while bytes.len() < MAX_HEAD_BYTES {
        let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| "No se pudo leer el sitio.".to_string())?
        else {
            break;
        };
        let start = bytes.len().saturating_sub(END.len() - 1);
        bytes.extend_from_slice(&chunk[..chunk.len().min(MAX_HEAD_BYTES - bytes.len())]);
        if let Some(pos) = bytes[start..]
            .windows(END.len())
            .position(|part| part.eq_ignore_ascii_case(END))
        {
            bytes.truncate(start + pos + END.len());
            break;
        }
    }
    Ok(encoding.decode(&bytes).0.into_owned())
}

pub fn normalize_and_validate(raw: &str) -> Result<Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Introduce la URL del sitio.".to_string());
    }

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };

    let parsed = Url::parse(&candidate).map_err(|_| "La URL no es válida.".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Solo se admiten direcciones http o https.".to_string());
    }
    if parsed.host_str().map(str::is_empty).unwrap_or(true) {
        return Err("La URL no tiene un dominio válido.".to_string());
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("La URL no puede incluir credenciales.".to_string());
    }

    Ok(parsed)
}

pub async fn fetch_metadata(raw_url: String) -> Result<SiteMetadata, String> {
    let parsed = normalize_and_validate(&raw_url)?;
    let client = http_client()?;

    let response = request_page(client, &parsed, BROWSER_USER_AGENT).await?;
    let response = if response.status().is_success() {
        response
    } else {
        let first_status = response.status();
        let first_url = response.url().clone();
        drop(response);

        // Algunos sitios bloquean el UA de navegador de escritorio pero sí
        // entregan la página con un UA mínimo. WhatsApp Web es un caso real.
        match request_page(client, &parsed, SIMPLE_USER_AGENT).await {
            Ok(retry) if retry.status().is_success() => retry,
            Ok(retry) => {
                let status = retry.status();
                return Ok(favicon_fallback(
                    retry.url(),
                    format!(
                        "El sitio respondió con el código {}. Se usará el favicon del dominio; puedes completar el nombre a mano.",
                        status.as_u16()
                    ),
                ));
            }
            Err(_) => {
                return Ok(favicon_fallback(
                    &first_url,
                    format!(
                        "El sitio respondió con el código {}. Se usará el favicon del dominio; puedes completar el nombre a mano.",
                        first_status.as_u16()
                    ),
                ));
            }
        }
    };

    let final_url = response.url().clone();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if !content_type.is_empty()
        && !content_type.contains("text/html")
        && !content_type.contains("application/xhtml")
    {
        return Err("La URL no devuelve una página web.".to_string());
    }

    let html = read_head(response).await?;

    Ok(SiteMetadata {
        title: extract_title(&html),
        icon_url: icon_or_fallback(&html, &final_url),
        site_url: final_url.to_string(),
        warning: None,
    })
}

async fn request_page(
    client: &reqwest::Client,
    url: &Url,
    user_agent: &str,
) -> Result<reqwest::Response, String> {
    client
        .get(url.clone())
        .header(reqwest::header::USER_AGENT, user_agent)
        .header(
            reqwest::header::ACCEPT,
            "text/html,application/xhtml+xml,application/xml;q=0.9,*/*;q=0.8",
        )
        .send()
        .await
        .map_err(|_| "No se pudo conectar con el sitio.".to_string())
}

fn icon_or_fallback(html: &str, base: &Url) -> Option<String> {
    extract_icon(html, base).or_else(|| default_favicon(base))
}

fn default_favicon(base: &Url) -> Option<String> {
    let mut icon = base.clone();
    icon.set_path("/favicon.ico");
    icon.set_query(None);
    icon.set_fragment(None);
    Some(icon.to_string())
}

fn favicon_fallback(base: &Url, warning: String) -> SiteMetadata {
    SiteMetadata {
        title: None,
        icon_url: default_favicon(base),
        site_url: base.to_string(),
        warning: Some(warning),
    }
}

fn extract_title(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let title_start = lower.find("<title")?;
    let open_end = lower[title_start..].find('>')? + title_start + 1;
    let close = lower[open_end..].find("</title>")? + open_end;
    let raw = html[open_end..close].trim();
    let decoded = decode_entities(raw);
    let cleaned = decoded.split_whitespace().collect::<Vec<_>>().join(" ");

    if cleaned.is_empty() {
        None
    } else {
        Some(cleaned.chars().take(120).collect())
    }
}

fn extract_icon(html: &str, base: &Url) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let mut position = 0usize;
    let mut best_score = 0u8;
    let mut best: Option<String> = None;

    while let Some(relative) = lower[position..].find("<link") {
        let start = position + relative;
        let Some(end_relative) = lower[start..].find('>') else {
            break;
        };
        let end = start + end_relative;
        let tag = &html[start..end];

        if let Some(rel) = attr_value(tag, "rel") {
            let rel_lower = rel.to_ascii_lowercase();
            if rel_lower.contains("icon") {
                if let Some(href) = attr_value(tag, "href") {
                    if let Ok(joined) = base.join(href.trim()) {
                        if matches!(joined.scheme(), "http" | "https") {
                            let sizes = attr_value(tag, "sizes").unwrap_or_default();
                            let score = if rel_lower.contains("apple-touch-icon") {
                                3
                            } else if sizes.contains("192")
                                || sizes.contains("180")
                                || sizes.contains("128")
                            {
                                2
                            } else {
                                1
                            };
                            if score > best_score {
                                best_score = score;
                                best = Some(joined.to_string());
                            }
                        }
                    }
                }
            }
        }

        position = end + 1;
    }

    best
}

fn attr_value(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{name}=");
    let mut search_from = 0usize;

    while let Some(relative) = lower[search_from..].find(&needle) {
        let index = search_from + relative;
        let boundary = lower[..index]
            .chars()
            .next_back()
            .map(|character| character.is_whitespace() || character == '<')
            .unwrap_or(true);
        if !boundary {
            search_from = index + needle.len();
            continue;
        }

        let rest = tag[index + needle.len()..].trim_start();
        let value = if let Some(stripped) = rest.strip_prefix('"') {
            stripped.split('"').next().map(|item| item.to_string())
        } else if let Some(stripped) = rest.strip_prefix('\'') {
            stripped.split('\'').next().map(|item| item.to_string())
        } else {
            rest.split(|character: char| character.is_whitespace() || character == '>')
                .next()
                .map(|item| item.trim_end_matches('/').to_string())
        };

        return value.filter(|item| !item.is_empty());
    }

    None
}

fn decode_entities(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut rest = value;

    while let Some(index) = rest.find('&') {
        output.push_str(&rest[..index]);
        let after = &rest[index + 1..];
        let entity = after
            .find(';')
            .filter(|end| *end <= 12)
            .map(|end| &after[..end]);

        if let Some(decoded) = entity.and_then(decode_entity) {
            output.push(decoded);
            rest = &after[entity.map(|item| item.len()).unwrap_or(0) + 1..];
            continue;
        }

        output.push('&');
        rest = after;
    }

    output.push_str(rest);
    output
}

fn decode_entity(entity: &str) -> Option<char> {
    if let Some(hexadecimal) = entity
        .strip_prefix("#x")
        .or_else(|| entity.strip_prefix("#X"))
    {
        return u32::from_str_radix(hexadecimal, 16)
            .ok()
            .and_then(char::from_u32);
    }
    if let Some(decimal) = entity.strip_prefix('#') {
        return decimal.parse::<u32>().ok().and_then(char::from_u32);
    }

    let character = match entity {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "aacute" => 'á',
        "Aacute" => 'Á',
        "eacute" => 'é',
        "Eacute" => 'É',
        "iacute" => 'í',
        "Iacute" => 'Í',
        "oacute" => 'ó',
        "Oacute" => 'Ó',
        "uacute" => 'ú',
        "Uacute" => 'Ú',
        "ntilde" => 'ñ',
        "Ntilde" => 'Ñ',
        "uuml" => 'ü',
        "Uuml" => 'Ü',
        "agrave" => 'à',
        "egrave" => 'è',
        "hellip" => '…',
        "mdash" => '—',
        "ndash" => '–',
        "laquo" => '«',
        "raquo" => '»',
        "middot" => '·',
        "copy" => '©',
        "reg" => '®',
        "deg" => '°',
        "times" => '×',
        "euro" => '€',
        "pound" => '£',
        "iexcl" => '¡',
        "iquest" => '¿',
        _ => return None,
    };

    Some(character)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_at_head_and_respects_the_declared_encoding() {
        let response = tauri::http::Response::builder()
            .header("content-type", "text/html; charset=windows-1252")
            .body(b"<title>Caf\xe9</title></HEAD><body>ignored".to_vec())
            .unwrap();
        let html = tauri::async_runtime::block_on(read_head(response.into())).unwrap();
        assert_eq!(html, "<title>Café</title></HEAD>");
    }

    #[test]
    fn limits_pages_without_a_closing_head() {
        let response = tauri::http::Response::new(vec![b'x'; MAX_HEAD_BYTES * 2]);
        let html = tauri::async_runtime::block_on(read_head(response.into())).unwrap();
        assert_eq!(html.len(), MAX_HEAD_BYTES);
    }

    #[test]
    fn adds_https_when_missing() {
        let url = normalize_and_validate("example.com").expect("valid url");
        assert_eq!(url.scheme(), "https");
        assert_eq!(url.host_str(), Some("example.com"));
    }

    #[test]
    fn rejects_unsupported_schemes_and_credentials() {
        assert!(normalize_and_validate("ftp://example.com").is_err());
        assert!(normalize_and_validate("https://user:secret@example.com").is_err());
        assert!(normalize_and_validate("javascript:alert(1)").is_err());
    }

    #[test]
    fn extracts_and_decodes_the_title() {
        let html = "<html><head><title>  Noti&oacute;n &amp; m&aacute;s  </title></head></html>";
        assert_eq!(extract_title(html).as_deref(), Some("Notión & más"));
    }

    #[test]
    fn decodes_numeric_entities() {
        let html = "<title>&#161;Hola &#x2014; mundo</title>";
        assert_eq!(extract_title(html).as_deref(), Some("¡Hola — mundo"));
    }

    #[test]
    fn extracts_the_best_icon() {
        let base = Url::parse("https://example.com/ruta/").expect("base url");
        let html = r#"
            <link rel="icon" href="/favicon.png" sizes="32x32">
            <link rel="apple-touch-icon" href="/apple.png" sizes="180x180">
        "#;
        let icon = extract_icon(html, &base).expect("icon");
        assert_eq!(icon, "https://example.com/apple.png");
    }

    #[test]
    fn reads_unquoted_icon_paths() {
        let base = Url::parse("https://example.com/").expect("base url");
        let html = "<link rel=icon href=/assets/favicon.png>";
        let icon = extract_icon(html, &base).expect("icon");
        assert_eq!(icon, "https://example.com/assets/favicon.png");
    }

    #[test]
    fn extracts_shortcut_icons() {
        let base = Url::parse("https://web.whatsapp.com/").expect("base url");
        let html = r#"<link rel="shortcut icon" href="https://static.whatsapp.net/rsrc.php/yd/r/test.webp">"#;
        let icon = extract_icon(html, &base).expect("icon");
        assert_eq!(icon, "https://static.whatsapp.net/rsrc.php/yd/r/test.webp");
    }

    #[test]
    fn falls_back_to_the_domain_favicon() {
        let base = Url::parse("https://web.whatsapp.com/").expect("base url");
        assert_eq!(
            default_favicon(&base).as_deref(),
            Some("https://web.whatsapp.com/favicon.ico")
        );

        let nested = Url::parse("https://example.com/app?x=1").expect("base url");
        assert_eq!(
            default_favicon(&nested).as_deref(),
            Some("https://example.com/favicon.ico")
        );
    }

    #[test]
    fn uses_the_domain_favicon_when_the_page_has_no_icon() {
        let base = Url::parse("https://example.com/app").expect("base url");
        let icon = icon_or_fallback("<html><head><title>App</title></head></html>", &base);
        assert_eq!(icon.as_deref(), Some("https://example.com/favicon.ico"));
    }
}
