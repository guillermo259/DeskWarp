import { ExternalLink, MoreHorizontal, Pencil, Play, Trash2 } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { KeyboardEvent } from 'react';
import { Icon, IconButton } from '@/atoms';
import { MenuItem } from '@/molecules/MenuItem';

interface AppMenuProps {
  appName: string;
  onLaunch: () => void;
  onEdit: () => void;
  onShortcut: () => void;
  onDelete: () => void;
}

export function AppMenu({
  appName,
  onLaunch,
  onEdit,
  onShortcut,
  onDelete,
}: AppMenuProps) {
  const [open, setOpen] = useState(false);
  const containerRef = useRef<HTMLDivElement | null>(null);
  const triggerRef = useRef<HTMLButtonElement | null>(null);
  const itemRefs = useRef<Array<HTMLButtonElement | null>>([]);

  useEffect(() => {
    if (!open) {
      return;
    }
    const frame = window.requestAnimationFrame(() => itemRefs.current[0]?.focus());
    const onPointerDown = (event: PointerEvent) => {
      if (
        containerRef.current &&
        event.target instanceof Node &&
        !containerRef.current.contains(event.target)
      ) {
        setOpen(false);
      }
    };
    document.addEventListener('pointerdown', onPointerDown);
    return () => {
      window.cancelAnimationFrame(frame);
      document.removeEventListener('pointerdown', onPointerDown);
    };
  }, [open]);

  const select = (action: () => void) => {
    setOpen(false);
    action();
  };

  const onMenuKeyDown = (event: KeyboardEvent<HTMLDivElement>) => {
    if (event.key === 'Escape') {
      event.stopPropagation();
      setOpen(false);
      triggerRef.current?.focus();
      return;
    }
    if (event.key === 'Tab') {
      setOpen(false);
      return;
    }
    if (event.key !== 'ArrowDown' && event.key !== 'ArrowUp') {
      return;
    }
    event.preventDefault();
    const items = itemRefs.current.filter((item): item is HTMLButtonElement => Boolean(item));
    if (items.length === 0) {
      return;
    }
    const currentIndex = items.findIndex((item) => item === document.activeElement);
    const direction = event.key === 'ArrowDown' ? 1 : -1;
    const nextIndex =
      currentIndex < 0
        ? 0
        : (currentIndex + direction + items.length) % items.length;
    items[nextIndex]?.focus();
  };

  return (
    <div ref={containerRef} className="relative">
      <IconButton
        ref={triggerRef}
        label={`Más acciones para ${appName}`}
        active={open}
        aria-haspopup="menu"
        aria-expanded={open}
        onClick={() => setOpen((previous) => !previous)}
        className="h-8 w-8"
      >
        <Icon icon={MoreHorizontal} size={16} />
      </IconButton>

      {open ? (
        <div
          role="menu"
          aria-label={`Acciones para ${appName}`}
          onKeyDown={onMenuKeyDown}
          className="absolute right-0 top-9 z-30 w-[224px] rounded-md border border-line bg-elevated p-1 shadow-panel"
        >
          <MenuItem
            ref={(node) => {
              itemRefs.current[0] = node;
            }}
            icon={Play}
            onClick={() => select(onLaunch)}
          >
            Abrir
          </MenuItem>
          <MenuItem
            ref={(node) => {
              itemRefs.current[1] = node;
            }}
            icon={Pencil}
            onClick={() => select(onEdit)}
          >
            Editar
          </MenuItem>
          <MenuItem
            ref={(node) => {
              itemRefs.current[2] = node;
            }}
            icon={ExternalLink}
            onClick={() => select(onShortcut)}
          >
            Crear acceso directo
          </MenuItem>
          <div role="separator" className="my-1 h-px bg-line" />
          <MenuItem
            ref={(node) => {
              itemRefs.current[3] = node;
            }}
            icon={Trash2}
            danger
            onClick={() => select(onDelete)}
          >
            Eliminar
          </MenuItem>
        </div>
      ) : null}
    </div>
  );
}
