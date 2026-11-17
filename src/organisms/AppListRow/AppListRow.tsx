import { Lock } from 'lucide-react';
import { AppIcon, AppMenu } from '@/molecules';
import type { WebAppConfig } from '@/types';
import { hostnameOf } from '@/utils';

interface AppListRowProps {
  app: WebAppConfig;
  onLaunch: (app: WebAppConfig) => void;
  onEdit: (app: WebAppConfig) => void;
  onShortcut: (app: WebAppConfig) => void;
  onDelete: (app: WebAppConfig) => void;
}

export function AppListRow({ app, onLaunch, onEdit, onShortcut, onDelete }: AppListRowProps) {
  return (
    <li className="group relative flex items-center gap-1 border-b border-line px-2 transition-colors duration-fast last:border-b-0 hover:bg-surface-hover">
      <button
        type="button"
        onClick={() => onLaunch(app)}
        aria-label={`Abrir ${app.name}`}
        className="flex min-w-0 flex-1 items-center gap-3 rounded-sm px-2 py-2 text-left focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-lime"
      >
        <AppIcon name={app.name} iconPath={app.iconPath} size={32} />
        <span className="min-w-0 flex-1">
          <span className="block truncate text-body font-medium text-ink">{app.name}</span>
          <span className="mt-0.5 flex items-center gap-1 text-caption text-muted">
            <Lock size={9} strokeWidth={2} className="shrink-0" aria-hidden="true" />
            <span className="truncate">{hostnameOf(app.url)}</span>
          </span>
        </span>
      </button>
      <span className="hidden w-28 shrink-0 text-caption text-muted-soft md:block">
        Perfil aislado
      </span>
      <AppMenu
        appName={app.name}
        onLaunch={() => onLaunch(app)}
        onEdit={() => onEdit(app)}
        onShortcut={() => onShortcut(app)}
        onDelete={() => onDelete(app)}
      />
    </li>
  );
}
