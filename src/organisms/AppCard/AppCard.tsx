import { ArrowUpRight, Lock } from 'lucide-react';
import { AppIcon, AppMenu } from '@/molecules';
import type { WebAppConfig } from '@/types';
import { hostnameOf } from '@/utils';

interface AppCardProps {
  app: WebAppConfig;
  onLaunch: (app: WebAppConfig) => void;
  onEdit: (app: WebAppConfig) => void;
  onShortcut: (app: WebAppConfig) => void;
  onDelete: (app: WebAppConfig) => void;
}

export function AppCard({ app, onLaunch, onEdit, onShortcut, onDelete }: AppCardProps) {
  return (
    <article className="group relative rounded-md border border-line bg-surface transition-colors duration-fast hover:border-line-strong hover:bg-surface-hover">
      <button
        type="button"
        onClick={() => onLaunch(app)}
        aria-label={`Abrir ${app.name}`}
        className="flex w-full flex-col rounded-md text-left focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-lime"
      >
        <span className="flex items-center gap-3 p-3">
          <AppIcon name={app.name} iconPath={app.iconPath} size={44} />
          <span className="min-w-0 flex-1 pr-8">
            <span className="block truncate text-emphasis font-medium text-ink">{app.name}</span>
            <span className="mt-0.5 flex items-center gap-1 text-caption text-muted">
              <Lock size={10} strokeWidth={2} className="shrink-0" aria-hidden="true" />
              <span className="truncate">{hostnameOf(app.url)}</span>
            </span>
          </span>
        </span>
        <span className="flex items-center justify-between border-t border-line px-3 py-2">
          <span className="inline-flex items-center gap-1 text-caption font-medium text-muted transition-colors duration-fast group-hover:text-ink">
            Abrir
            <ArrowUpRight size={12} strokeWidth={2} aria-hidden="true" />
          </span>
          <span className="text-caption text-muted-soft">Perfil aislado</span>
        </span>
      </button>

      <div className="absolute right-2 top-2">
        <AppMenu
          appName={app.name}
          onLaunch={() => onLaunch(app)}
          onEdit={() => onEdit(app)}
          onShortcut={() => onShortcut(app)}
          onDelete={() => onDelete(app)}
        />
      </div>
    </article>
  );
}
