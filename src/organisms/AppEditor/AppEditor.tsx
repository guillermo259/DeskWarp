import { AlertCircle, ChevronDown, Info, Lock, X } from 'lucide-react';
import { open } from '@tauri-apps/plugin-dialog';
import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { importIcon } from '@/api';
import { Button, Icon, IconButton, Input, Spinner, Textarea } from '@/atoms';
import { useFocusTrap, useSiteMetadata } from '@/hooks';
import { AppIcon, FormField } from '@/molecules';
import type { WebAppConfig, WebAppInput } from '@/types';
import { cn, errorMessage, isValidWebUrl, normalizeUrl } from '@/utils';

interface AppEditorProps {
  app: WebAppConfig | null;
  onClose: () => void;
  onSave: (input: WebAppInput) => Promise<void>;
  saving: boolean;
  error: string | null;
}

interface FieldErrors {
  name?: string;
  url?: string;
}

export function AppEditor({ app, onClose, onSave, saving, error }: AppEditorProps) {
  const isEdit = app !== null;
  const nameRef = useRef<HTMLInputElement>(null);
  const autoDetectRef = useRef('');

  const [name, setName] = useState(app?.name ?? '');
  const [url, setUrl] = useState(app?.url ?? '');
  const [iconPath, setIconPath] = useState(app?.iconPath ?? '');
  const [iconSourceUrl, setIconSourceUrl] = useState('');
  const [userAgent, setUserAgent] = useState(app?.userAgent ?? '');
  const [injectCss, setInjectCss] = useState(app?.injectCss ?? '');
  const [injectJs, setInjectJs] = useState(app?.injectJs ?? '');
  const [advanced, setAdvanced] = useState(
    Boolean(app?.userAgent || app?.injectCss || app?.injectJs),
  );
  const [errors, setErrors] = useState<FieldErrors>({});
  const [iconError, setIconError] = useState('');
  const [detectedTitle, setDetectedTitle] = useState('');
  const [detectedWarning, setDetectedWarning] = useState('');

  const metadata = useSiteMetadata();
  const dialogRef = useFocusTrap<HTMLDivElement>(true, nameRef);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !saving) {
        event.preventDefault();
        onClose();
      }
    };
    document.addEventListener('keydown', onKeyDown);
    return () => document.removeEventListener('keydown', onKeyDown);
  }, [onClose, saving]);

  const handleDetect = async () => {
    const normalized = normalizeUrl(url);
    if (!isValidWebUrl(normalized)) {
      setErrors((previous) => ({
        ...previous,
        url: 'Introduce una URL http o https válida.',
      }));
      return;
    }

    setUrl(normalized);
    setErrors((previous) => ({ ...previous, url: undefined }));
    setDetectedWarning('');

    const data = await metadata.detect(normalized);
    if (!data) {
      return;
    }
    if (!name.trim() && data.title) {
      setName(data.title);
    }
    if (!iconPath && data.iconUrl) {
      setIconSourceUrl(data.iconUrl);
    }
    setDetectedTitle(data.title ?? '');
    setDetectedWarning(data.warning ?? '');
  };

  const handleUrlBlur = () => {
    if (isEdit || name.trim() || iconPath || iconSourceUrl || metadata.loading) {
      return;
    }
    const normalized = normalizeUrl(url);
    if (!isValidWebUrl(normalized) || autoDetectRef.current === normalized) {
      return;
    }
    autoDetectRef.current = normalized;
    void handleDetect();
  };

  const handleChooseIcon = async () => {
    setIconError('');
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [
          { name: 'Iconos', extensions: ['png', 'ico', 'jpg', 'jpeg', 'webp', 'svg'] },
        ],
      });
      if (typeof selected !== 'string') {
        return;
      }
      const token = `${app?.id ?? 'nueva'}-${Date.now().toString(36)}`;
      const storedPath = await importIcon(selected, token);
      setIconPath(storedPath);
      setIconSourceUrl('');
    } catch (cause) {
      setIconError(errorMessage(cause, 'No se pudo usar el icono seleccionado.'));
    }
  };

  const clearIcon = () => {
    setIconPath('');
    setIconSourceUrl('');
    setIconError('');
  };

  const handleSubmit = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const nextErrors: FieldErrors = {};
    if (!name.trim()) {
      nextErrors.name = 'Escribe un nombre para la aplicación.';
    }
    const normalized = normalizeUrl(url);
    if (!normalized) {
      nextErrors.url = 'Introduce la URL del sitio.';
    } else if (!isValidWebUrl(normalized)) {
      nextErrors.url = 'Debe ser una dirección http o https válida.';
    }

    setErrors(nextErrors);
    if (nextErrors.name || nextErrors.url) {
      return;
    }

    await onSave({
      id: app?.id,
      name: name.trim(),
      url: normalized,
      iconPath: iconPath || undefined,
      iconSourceUrl: iconSourceUrl || undefined,
      userAgent: userAgent.trim() || undefined,
      injectCss: injectCss.trim() || undefined,
      injectJs: injectJs.trim() || undefined,
    });
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center overflow-y-auto bg-overlay p-6"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !saving) {
          onClose();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="app-editor-title"
        aria-describedby="app-editor-description"
        className="flex max-h-[88vh] w-full max-w-[600px] flex-col overflow-hidden rounded-lg border border-line bg-surface shadow-dialog"
      >
        <header className="flex shrink-0 items-start justify-between gap-4 border-b border-line px-5 py-4">
          <div>
            <h2 id="app-editor-title" className="text-emphasis font-semibold text-ink">
              {isEdit ? 'Editar WebApp' : 'Nueva WebApp'}
            </h2>
            <p id="app-editor-description" className="mt-0.5 text-caption text-muted">
              Se abrirá en su propia ventana, con un perfil aislado.
            </p>
          </div>
          <IconButton label="Cerrar" onClick={onClose} disabled={saving}>
            <Icon icon={X} size={15} />
          </IconButton>
        </header>

        <form onSubmit={handleSubmit} className="flex min-h-0 flex-1 flex-col">
          <div className="min-h-0 flex-1 space-y-5 overflow-y-auto px-5 py-5">
            {error ? (
              <div
                role="alert"
                className="flex items-start gap-2 rounded-sm border border-danger-border bg-danger-surface px-3 py-2 text-caption text-danger-text"
              >
                <Icon icon={AlertCircle} size={14} className="mt-px" />
                <span>{error}</span>
              </div>
            ) : null}

            <div className="flex flex-wrap items-center gap-3 rounded-md border border-line bg-canvas p-3">
              <AppIcon
                name={name || 'Nueva'}
                iconPath={iconPath}
                remoteSrc={iconSourceUrl || undefined}
                size={44}
              />
              <div className="min-w-0 flex-1">
                <p className="text-body font-medium text-ink">Icono</p>
                <p className="mt-0.5 truncate text-caption text-muted">
                  {iconPath
                    ? 'Imagen personalizada'
                    : iconSourceUrl
                      ? 'Obtenido del sitio web'
                      : 'Se detecta al escribir la URL'}
                </p>
              </div>
              <div className="flex items-center gap-1">
                {iconPath || iconSourceUrl ? (
                  <Button variant="ghost" size="sm" onClick={clearIcon}>
                    Quitar
                  </Button>
                ) : null}
                <Button variant="secondary" size="sm" onClick={() => void handleChooseIcon()}>
                  Elegir…
                </Button>
              </div>
              {iconError ? (
                <p role="alert" className="w-full text-caption text-danger-text">
                  {iconError}
                </p>
              ) : null}
            </div>

            <FormField label="Nombre" htmlFor="app-name" error={errors.name}>
              <Input
                id="app-name"
                ref={nameRef}
                value={name}
                onChange={(event) => {
                  setName(event.target.value);
                  setErrors((previous) => ({ ...previous, name: undefined }));
                }}
                placeholder="WhatsApp Personal"
                autoComplete="off"
                maxLength={80}
                aria-invalid={Boolean(errors.name)}
                aria-describedby={errors.name ? 'app-name-error' : undefined}
              />
            </FormField>

            <FormField label="URL" htmlFor="app-url" hint="http o https" error={errors.url}>
              <div className="flex items-center gap-2">
                <Input
                  id="app-url"
                  value={url}
                  onChange={(event) => {
                    setUrl(event.target.value);
                    setErrors((previous) => ({ ...previous, url: undefined }));
                  }}
                  onBlur={handleUrlBlur}
                  placeholder="https://web.whatsapp.com"
                  inputMode="url"
                  autoComplete="off"
                  spellCheck={false}
                  maxLength={2048}
                  aria-invalid={Boolean(errors.url)}
                  aria-describedby={errors.url ? 'app-url-error' : undefined}
                />
                <Button
                  variant="secondary"
                  onClick={() => void handleDetect()}
                  disabled={metadata.loading || !url.trim()}
                >
                  {metadata.loading ? <Spinner size={14} /> : null}
                  <span>Detectar</span>
                </Button>
              </div>

              {metadata.loading ? (
                <p role="status" className="flex items-center gap-1.5 text-caption text-muted">
                  <Spinner size={12} />
                  Obteniendo título e icono…
                </p>
              ) : null}
              {!metadata.loading && metadata.error ? (
                <p role="alert" className="flex items-start gap-1.5 text-caption text-danger-text">
                  <Icon icon={AlertCircle} size={12} className="mt-px" />
                  <span>{metadata.error}</span>
                </p>
              ) : null}
              {!metadata.loading && !metadata.error && detectedTitle ? (
                <p role="status" className="text-caption text-muted">
                  Título detectado: <span className="text-ink">{detectedTitle}</span>
                </p>
              ) : null}
              {!metadata.loading && !metadata.error && detectedWarning ? (
                <p role="status" className="flex items-start gap-1.5 text-caption text-muted">
                  <Icon icon={Info} size={12} className="mt-px" />
                  <span>{detectedWarning}</span>
                </p>
              ) : null}
            </FormField>

            <div className="border-t border-line pt-4">
              <button
                type="button"
                aria-expanded={advanced}
                onClick={() => setAdvanced((previous) => !previous)}
                className="flex w-full items-center justify-between gap-3 rounded-sm py-1 text-left focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-lime focus-visible:ring-offset-2 focus-visible:ring-offset-surface"
              >
                <span>
                  <span className="block text-body font-medium text-ink">
                    Opciones avanzadas
                  </span>
                  <span className="mt-0.5 block text-caption text-muted">
                    User-Agent, CSS y JavaScript
                  </span>
                </span>
                <Icon
                  icon={ChevronDown}
                  size={16}
                  className={cn(
                    'text-muted transition-transform duration-fast',
                    advanced && 'rotate-180',
                  )}
                />
              </button>

              {advanced ? (
                <div className="mt-4 space-y-4">
                  <FormField
                    label="User-Agent personalizado"
                    htmlFor="app-user-agent"
                    hint="Opcional"
                  >
                    <Input
                      id="app-user-agent"
                      value={userAgent}
                      onChange={(event) => setUserAgent(event.target.value)}
                      placeholder="Mozilla/5.0 …"
                      autoComplete="off"
                      spellCheck={false}
                    />
                  </FormField>
                  <FormField label="CSS personalizado" htmlFor="app-css" hint="Opcional">
                    <Textarea
                      id="app-css"
                      value={injectCss}
                      onChange={(event) => setInjectCss(event.target.value)}
                      placeholder="/* Oculta elementos o ajusta el tema */"
                      spellCheck={false}
                      className="font-mono text-caption leading-relaxed"
                    />
                  </FormField>
                  <FormField
                    label="JavaScript personalizado"
                    htmlFor="app-js"
                    hint="Opcional"
                  >
                    <Textarea
                      id="app-js"
                      value={injectJs}
                      onChange={(event) => setInjectJs(event.target.value)}
                      placeholder="// Se ejecuta en cada visita"
                      spellCheck={false}
                      className="font-mono text-caption leading-relaxed"
                    />
                  </FormField>
                  <p className="text-caption leading-relaxed text-muted-soft">
                    El CSS y el JavaScript se aplican en cada carga de la WebApp. Úsalos solo con
                    sitios de confianza.
                  </p>
                </div>
              ) : null}
            </div>
          </div>

          <footer className="flex shrink-0 items-center justify-between gap-3 border-t border-line px-5 py-3">
            <span className="hidden items-center gap-1.5 text-caption text-muted sm:flex">
              <Icon icon={Lock} size={11} />
              Perfil aislado
            </span>
            <div className="ml-auto flex items-center gap-2">
              <Button variant="ghost" onClick={onClose} disabled={saving}>
                Cancelar
              </Button>
              <Button type="submit" variant="primary" disabled={saving}>
                {saving ? <Spinner size={14} /> : null}
                {saving ? 'Guardando…' : isEdit ? 'Guardar cambios' : 'Crear WebApp'}
              </Button>
            </div>
          </footer>
        </form>
      </div>
    </div>
  );
}
