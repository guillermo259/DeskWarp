import { ArrowUpCircle, X } from 'lucide-react';
import { Button, Icon } from '@/atoms';

interface UpdateBannerProps {
  current: string;
  available: string;
  onOpen: () => void;
  onDismiss: () => void;
}

export function UpdateBanner({ current, available, onOpen, onDismiss }: UpdateBannerProps) {
  return (
    <div
      role="status"
      aria-label="Versión nueva disponible"
      className="mb-6 flex items-center gap-3 rounded-md border border-line bg-surface px-4 py-3"
    >
      <Icon icon={ArrowUpCircle} size={18} className="shrink-0 text-lime" />
      <p className="min-w-0 flex-1 text-body text-ink">
        Hay una versión nueva: <strong className="font-semibold">DeskWarp {available}</strong>.{' '}
        <span className="text-muted">Tienes la {current}.</span>
      </p>
      <Button size="sm" variant="primary" onClick={onOpen}>
        Ver descarga
      </Button>
      <Button size="sm" variant="ghost" aria-label="Descartar aviso" onClick={onDismiss}>
        <Icon icon={X} size={14} />
      </Button>
    </div>
  );
}
