use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebAppConfig {
    pub id: String,
    pub name: String,
    pub url: String,
    #[serde(default)]
    pub icon_path: String,
    #[serde(default)]
    pub user_agent: Option<String>,
    #[serde(default)]
    pub inject_css: Option<String>,
    #[serde(default)]
    pub inject_js: Option<String>,
    #[serde(default)]
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub enable_notifications: bool,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WebAppInput {
    pub id: Option<String>,
    pub name: String,
    pub url: String,
    pub icon_path: Option<String>,
    pub icon_source_url: Option<String>,
    pub user_agent: Option<String>,
    pub inject_css: Option<String>,
    pub inject_js: Option<String>,
}
