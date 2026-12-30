import { FolderOpen, Lock, RefreshCw } from 'lucide-react';
import { Icon } from '@/atoms';
import type { UpdateStatus } from '@/types';
import { pluralize } from '@/utils';

interface StatusBarProps {
  count: number;
  closeOnLaunch: boolean;
  onCloseOnLaunchChange: (enabled: boolean) => void;
  onOpenData: () => void;
  updates: UpdateStatus | null;
  checkingUpdates: boolean;
  onCheckUpdates: () => void;
  onUpdateNoticesChange: (enabled: boolean) => void;
}

const action =
  'inline-flex h-7 items-center gap-1 rounded-[4px] px-1 text-caption text-muted transition-colors duration-fast hover:text-ink focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-lime focus-visible:ring-offset-2 focus-visible:ring-offset-canvas disabled:opacity-40';

export function StatusBar({
  count,
  onOpenData,
  closeOnLaunch,
  onCloseOnLaunchChange,
  updates,
  checkingUpdates,
  onCheckUpdates,
  onUpdateNoticesChange,
}: StatusBarProps) {
  return (
    <footer className="flex h-7 shrink-0 items-center justify-between border-t border-line px-4 text-caption text-muted">
      <span className="truncate">
        {pluralize(count, 'aplicación', 'aplicaciones')}
        <span className="mx-1.5" aria-hidden="true">
          ·
        </span>
        {pluralize(count, 'perfil aislado', 'perfiles aislados')}
      </span>
      <span className="flex shrink-0 items-center gap-3">
        <label
          className="inline-flex h-7 cursor-pointer items-center gap-1.5 hover:text-ink"
          title="Libera memoria al abrir una WebApp. Vuelve a ejecutar DeskWarp para recuperar el panel."
        >
          <input
            type="checkbox"
            className="h-3.5 w-3.5 accent-lime"
            checked={closeOnLaunch}
            onChange={(event) => onCloseOnLaunchChange(event.target.checked)}
          />
          Cerrar panel al abrir una WebApp
        </label>
        <label
          className="inline-flex h-7 cursor-pointer items-center gap-1.5 hover:text-ink"
          title="Consulta GitHub una vez al día y avisa cuando hay una versión nueva."
        >
          <input
            type="checkbox"
            className="h-3.5 w-3.5 accent-lime"
            checked={updates?.enabled ?? true}
            disabled={!updates}
            onChange={(event) => onUpdateNoticesChange(event.target.checked)}
          />
          Avisar de versiones nuevas
        </label>
        <button
          type="button"
          onClick={onCheckUpdates}
          disabled={checkingUpdates}
          title="Buscar actualizaciones"
          aria-label="Buscar actualizaciones"
          className={action}
        >
          <Icon icon={RefreshCw} size={11} className={checkingUpdates ? 'animate-spin' : undefined} />
          {updates ? `v${updates.current}` : 'Versión'}
        </button>
        <span className="flex items-center gap-1.5">
          <Icon icon={Lock} size={10} />
          Solo local
        </span>
        <button
          type="button"
          onClick={onOpenData}
          className={action}
        >
          <Icon icon={FolderOpen} size={11} />
          Abrir datos
        </button>
      </span>
    </footer>
  );
}
