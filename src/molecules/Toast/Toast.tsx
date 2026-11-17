import { AlertCircle, CheckCircle2, X } from 'lucide-react';
import { Icon, IconButton } from '@/atoms';
import type { ToastItem } from '@/types';
import { cn } from '@/utils';

interface ToastProps {
  toast: ToastItem;
  onDismiss: (id: number) => void;
}

export function Toast({ toast, onDismiss }: ToastProps) {
  const isError = toast.tone === 'error';

  return (
    <div
      role={isError ? 'alert' : 'status'}
      aria-atomic="true"
      className="pointer-events-auto flex w-full items-start gap-2.5 rounded-md border border-line bg-elevated p-3 shadow-panel animate-[toast-in_160ms_ease-out]"
    >
      <Icon
        icon={isError ? AlertCircle : CheckCircle2}
        size={16}
        className={cn('mt-0.5', isError ? 'text-danger-text' : 'text-lime')}
      />
      <div className="min-w-0 flex-1">
        <p className="text-body font-medium text-ink">{toast.title}</p>
        {toast.description ? (
          <p className="mt-0.5 text-caption leading-snug text-muted">{toast.description}</p>
        ) : null}
      </div>
      <IconButton
        label="Descartar notificación"
        size="sm"
        onClick={() => onDismiss(toast.id)}
        className="-mr-1 -mt-1"
      >
        <Icon icon={X} size={13} />
      </IconButton>
    </div>
  );
}
