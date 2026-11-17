import { Plus, Search } from 'lucide-react';
import { Button, Icon, Kbd, Logo } from '@/atoms';
import { modKeyLabel } from '@/utils';

interface EmptyStateProps {
  variant: 'empty' | 'no-results';
  query?: string;
  onCreate: () => void;
  onClear: () => void;
}

export function EmptyState({ variant, query, onCreate, onClear }: EmptyStateProps) {
  if (variant === 'no-results') {
    return (
      <div className="flex flex-col items-center px-6 py-20 text-center">
        <div className="flex h-11 w-11 items-center justify-center rounded-md border border-line bg-elevated text-muted">
          <Icon icon={Search} size={20} />
        </div>
        <h2 className="mt-4 text-title font-semibold text-ink">Sin resultados</h2>
        <p className="mt-2 max-w-[46ch] text-body leading-relaxed text-muted">
          No hay aplicaciones que coincidan con «{query}». Prueba con otro nombre o dominio.
        </p>
        <Button variant="secondary" size="sm" className="mt-5" onClick={onClear}>
          Limpiar búsqueda
        </Button>
      </div>
    );
  }

  return (
    <div className="flex flex-col items-center px-6 py-20 text-center">
      <Logo size={72} alt="DeskWarp" />
      <h2 className="mt-5 text-title font-semibold tracking-[-0.01em] text-ink">
        Aún no hay aplicaciones
      </h2>
      <p className="mt-2 max-w-[44ch] text-body leading-relaxed text-muted">
        Convierte cualquier sitio web en una app independiente, con su propio icono, ventana y
        sesión aislada.
      </p>
      <Button variant="primary" className="mt-6" onClick={onCreate}>
        <Icon icon={Plus} size={14} />
        Crear mi primera WebApp
      </Button>
      <p className="mt-3 flex items-center gap-1.5 text-caption text-muted-soft">
        o pulsa <Kbd>{modKeyLabel === '⌘' ? '⌘N' : 'Ctrl N'}</Kbd>
      </p>
    </div>
  );
}
