import { AlertCircle } from 'lucide-react';
import { useMemo, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { createShortcut, launchWebApp, openDataDir, openReleasePage } from '@/api';
import { Button, Icon } from '@/atoms';
import { useHotkeys, useToasts, useUpdates, useWebApps } from '@/hooks';
import {
  AppEditor,
  AppsView,
  DeleteDialog,
  EmptyState,
  ToastsRegion,
  UpdateBanner,
} from '@/organisms';
import { DashboardTemplate } from '@/templates';
import type { AppView, WebAppConfig, WebAppInput } from '@/types';
import { errorMessage, hostnameOf, normalizeText, shortcutLabel } from '@/utils';

const GRID_SKELETON = Array.from({ length: 6 }, (_, index) => index);

export function DashboardPage() {
  const { apps, loading, error, reload, createOrUpdate, remove } = useWebApps();
  const { toasts, push, dismiss } = useToasts();
  const updates = useUpdates();

  const [query, setQuery] = useState('');
  const [closeOnLaunch, setCloseOnLaunch] = useState(
    () => window.localStorage.getItem('deskwarp:closeOnLaunch') !== 'false',
  );
  const launching = useRef(new Set<string>());
  const busy = useRef(false);
  const [view, setView] = useState<AppView>(() =>
    window.localStorage.getItem('deskwarp:view') === 'list' ? 'list' : 'grid',
  );
  const [editorApp, setEditorApp] = useState<WebAppConfig | null | undefined>(undefined);
  const [saving, setSaving] = useState(false);
  const [editorError, setEditorError] = useState<string | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<WebAppConfig | null>(null);
  const [deleting, setDeleting] = useState(false);
  const [deleteError, setDeleteError] = useState<string | null>(null);
  busy.current = editorApp !== undefined || deleteTarget !== null;

  const searchRef = useRef<HTMLInputElement>(null);
  const searchShortcut = shortcutLabel('K');

  const searchIndex = useMemo(
    () => apps.map((app) => [normalizeText(app.name), normalizeText(hostnameOf(app.url))]),
    [apps],
  );
  const filteredApps = useMemo(() => {
    const needle = normalizeText(query.trim());
    if (!needle) {
      return apps;
    }
    return apps.filter((_, i) => searchIndex[i].some((text) => text.includes(needle)));
  }, [apps, query, searchIndex]);

  const openCreate = () => {
    if (saving) {
      return;
    }
    setEditorError(null);
    setEditorApp(null);
  };

  useHotkeys([
    {
      key: 'k',
      mod: true,
      handler: () => {
        searchRef.current?.focus();
        searchRef.current?.select();
      },
    },
    {
      key: 'n',
      mod: true,
      handler: () => {
        if (editorApp === undefined) {
          openCreate();
        }
      },
    },
  ]);

  const handleViewChange = (nextView: AppView) => {
    setView(nextView);
    window.localStorage.setItem('deskwarp:view', nextView);
  };

  const handleLaunch = async (app: WebAppConfig) => {
    if (launching.current.has(app.id)) return;
    launching.current.add(app.id);
    try {
      await launchWebApp(app.id);
      if (closeOnLaunch && !busy.current && launching.current.size === 1) {
        try {
          await invoke('close_dashboard');
        } catch (cause) {
          push({ tone: 'error', title: 'No se pudo cerrar el panel', description: errorMessage(cause) });
        }
      }
    } catch (cause) {
      push({
        tone: 'error',
        title: 'No se pudo abrir la WebApp',
        description: errorMessage(cause),
      });
    } finally {
      launching.current.delete(app.id);
    }
  };

  const handleSave = async (input: WebAppInput) => {
    setSaving(true);
    setEditorError(null);
    try {
      const saved = await createOrUpdate(input);
      setEditorApp(undefined);
      push({
        tone: 'success',
        title: editorApp ? 'Cambios guardados' : 'WebApp creada',
        description: saved.name,
      });
    } catch (cause) {
      setEditorError(errorMessage(cause, 'No se pudo guardar la WebApp.'));
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async () => {
    if (!deleteTarget) {
      return;
    }
    setDeleting(true);
    setDeleteError(null);
    try {
      await remove(deleteTarget.id);
      push({
        tone: 'success',
        title: 'WebApp eliminada',
        description: deleteTarget.name,
      });
      setDeleteTarget(null);
    } catch (cause) {
      setDeleteError(errorMessage(cause, 'No se pudo eliminar la WebApp.'));
    } finally {
      setDeleting(false);
    }
  };

  const handleShortcut = async (app: WebAppConfig) => {
    try {
      await createShortcut(app.id);
      push({
        tone: 'success',
        title: 'Acceso directo creado',
        description: `«${app.name}» ya aparece en el menú de aplicaciones.`,
      });
    } catch (cause) {
      push({
        tone: 'error',
        title: 'No se pudo crear el acceso directo',
        description: errorMessage(cause),
      });
    }
  };

  const handleOpenData = async () => {
    try {
      await openDataDir();
    } catch (cause) {
      push({
        tone: 'error',
        title: 'No se pudo abrir la carpeta',
        description: errorMessage(cause),
      });
    }
  };

  const report = (title: string, cause: unknown) =>
    push({ tone: 'error', title, description: errorMessage(cause) });

  const handleCheckUpdates = async () => {
    try {
      const next = await updates.check();
      if (!next.available) {
        push({ tone: 'success', title: 'Estás al día', description: `DeskWarp ${next.current}` });
      }
    } catch (cause) {
      report('No se pudo buscar actualizaciones', cause);
    }
  };

  return (
    <>
      <DashboardTemplate
        query={query}
        onQueryChange={setQuery}
        searchRef={searchRef}
        view={view}
        onViewChange={handleViewChange}
        onNew={openCreate}
        searchShortcut={searchShortcut}
        count={apps.length}
        closeOnLaunch={closeOnLaunch}
        onCloseOnLaunchChange={(enabled) => {
          window.localStorage.setItem('deskwarp:closeOnLaunch', String(enabled));
          setCloseOnLaunch(enabled);
        }}
        onOpenData={() => void handleOpenData()}
        updates={updates.status}
        checkingUpdates={updates.checking}
        onCheckUpdates={() => void handleCheckUpdates()}
        onUpdateNoticesChange={(enabled) =>
          void updates
            .setNotices(enabled)
            .catch((cause) => report('No se pudo guardar la preferencia', cause))
        }
      >
        {updates.status && updates.available ? (
          <UpdateBanner
            current={updates.status.current}
            available={updates.available}
            onOpen={() =>
              void openReleasePage(updates.available as string).catch((cause) =>
                report('No se pudo abrir la descarga', cause),
              )
            }
            onDismiss={updates.dismiss}
          />
        ) : null}
        <div className="mb-6">
          <h1 className="text-display font-semibold tracking-[-0.02em] text-ink">Aplicaciones</h1>
          <p className="mt-1 text-body text-muted">
            Sitios web convertidos en apps independientes, con su propio perfil.
          </p>
        </div>

        <div aria-busy={loading}>
          {loading ? (
            <div
              aria-hidden="true"
              className="grid grid-cols-[repeat(auto-fill,minmax(248px,1fr))] gap-3"
            >
              {GRID_SKELETON.map((item) => (
                <div
                  key={item}
                  className="h-[104px] animate-pulse rounded-md border border-line bg-surface"
                />
              ))}
            </div>
          ) : error ? (
            <div className="rounded-md border border-line bg-surface p-6">
              <div className="flex items-start gap-3">
                <Icon icon={AlertCircle} size={18} className="mt-0.5 text-danger-text" />
                <div>
                  <h2 className="text-emphasis font-medium text-ink">
                    No se pudieron cargar las aplicaciones
                  </h2>
                  <p className="mt-1 max-w-[60ch] text-body leading-relaxed text-muted">
                    {error}
                  </p>
                  <Button size="sm" className="mt-4" onClick={() => void reload()}>
                    Reintentar
                  </Button>
                </div>
              </div>
            </div>
          ) : apps.length === 0 ? (
            <EmptyState variant="empty" onCreate={openCreate} onClear={() => setQuery('')} />
          ) : filteredApps.length === 0 ? (
            <EmptyState
              variant="no-results"
              query={query.trim()}
              onCreate={openCreate}
              onClear={() => setQuery('')}
            />
          ) : (
            <AppsView
              view={view}
              apps={filteredApps}
              onLaunch={(app) => void handleLaunch(app)}
              onEdit={(app) => {
                setEditorError(null);
                setEditorApp(app);
              }}
              onShortcut={(app) => void handleShortcut(app)}
              onDelete={(app) => {
                setDeleteError(null);
                setDeleteTarget(app);
              }}
            />
          )}
        </div>
      </DashboardTemplate>

      {editorApp !== undefined ? (
        <AppEditor
          key={editorApp?.id ?? 'new'}
          app={editorApp}
          saving={saving}
          error={editorError}
          onClose={() => {
            if (!saving) {
              setEditorApp(undefined);
              setEditorError(null);
            }
          }}
          onSave={handleSave}
        />
      ) : null}

      {deleteTarget ? (
        <DeleteDialog
          app={deleteTarget}
          busy={deleting}
          error={deleteError}
          onClose={() => {
            if (!deleting) {
              setDeleteTarget(null);
              setDeleteError(null);
            }
          }}
          onConfirm={handleDelete}
        />
      ) : null}

      <ToastsRegion toasts={toasts} onDismiss={dismiss} />
    </>
  );
}
