import { forwardRef } from 'react';
import type { ButtonHTMLAttributes } from 'react';
import type { LucideIcon } from 'lucide-react';
import { Icon } from '@/atoms';
import { cn } from '@/utils';

interface MenuItemProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  icon: LucideIcon;
  danger?: boolean;
}

export const MenuItem = forwardRef<HTMLButtonElement, MenuItemProps>(function MenuItem(
  { icon, danger = false, className, children, type = 'button', ...props },
  ref,
) {
  return (
    <button
      ref={ref}
      type={type}
      role="menuitem"
      tabIndex={-1}
      className={cn(
        'flex h-8 w-full items-center gap-2 rounded-[5px] px-2 text-left text-body transition-colors duration-fast focus-visible:bg-raised focus-visible:outline-none',
        danger ? 'text-danger-text hover:bg-danger-surface' : 'text-ink hover:bg-raised',
        className,
      )}
      {...props}
    >
      <Icon icon={icon} size={14} className={danger ? undefined : 'text-muted'} />
      <span className="truncate">{children}</span>
    </button>
  );
});
