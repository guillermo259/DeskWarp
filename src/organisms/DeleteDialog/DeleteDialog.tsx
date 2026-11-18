import { AlertCircle, Trash2, X } from 'lucide-react';
import { useEffect, useRef } from 'react';
import { Button, Icon, IconButton, Spinner } from '@/atoms';
import { useFocusTrap } from '@/hooks';
import type { WebAppConfig } from '@/types';

interface DeleteDialogProps {
  app: WebAppConfig;
  onClose: () => void;
  onConfirm: () => Promise<void>;
  busy: boolean;
  error: string | null;
}

export function DeleteDialog({ app, onClose, onConfirm, busy, error }: DeleteDialogProps) {
  const cancelRef = useRef<HTMLButtonElement>(null);
  const dialogRef = useFocusTrap<HTMLDivElement>(true, cancelRef);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !busy) {
        event.preventDefault();
        onClose();
      }
    };
    document.addEventListener('keydown', onKeyDown);
    return () => document.removeEventListener('keydown', onKeyDown);
  }, [busy, onClose]);

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-overlay p-6"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget && !busy) {
          onClose();
        }
      }}
    >
      <div
        ref={dialogRef}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby="delete-dialog-title"
        aria-describedby="delete-dialog-description"
        className="w-full max-w-[420px] rounded-lg border border-line bg-surface p-5 shadow-dialog"
      >
        <div className="flex items-start justify-between gap-4">
          <div className="flex h-9 w-9 items-center justify-center rounded-md border border-danger-border bg-danger-surface text-danger-text">
            <Icon icon={Trash2} size={17} />
          </div>
          <IconButton label="Cerrar" onClick={onClose} disabled={busy}>
            <Icon icon={X} size={15} />
          </IconButton>
        </div>

        <h2 id="delete-dialog-title" className="mt-4 text-emphasis font-semibold text-ink">
          Eliminar «{app.name}»
        </h2>
        <div
          id="delete-dialog-description"
          className="mt-2 space-y-2 text-body leading-relaxed text-muted"
        >
          <p>Además de la WebApp, se eliminarán de este equipo:</p>
          <ul className="list-disc space-y-1 pl-5">
            <li>Su acceso directo.</li>
            <li>Su perfil de navegación: cookies y sesión guardada.</li>
          </ul>
          <p>Tendrás que volver a iniciar sesión en el sitio.</p>
        </div>

        {error ? (
          <div
            role="alert"
            className="mt-4 flex items-start gap-2 rounded-sm border border-danger-border bg-danger-surface px-3 py-2 text-caption text-danger-text"
          >
            <Icon icon={AlertCircle} size={14} className="mt-px" />
            <span>{error}</span>
          </div>
        ) : null}

        <div className="mt-5 flex justify-end gap-2">
          <Button ref={cancelRef} variant="ghost" onClick={onClose} disabled={busy}>
            Cancelar
          </Button>
          <Button variant="danger" onClick={() => void onConfirm()} disabled={busy}>
            {busy ? <Spinner size={14} /> : null}
            {busy ? 'Eliminando…' : 'Eliminar'}
          </Button>
        </div>
      </div>
    </div>
  );
}
