import type { ReactNode } from 'react';
import { cn } from '@/utils';

interface KbdProps {
  children: ReactNode;
  className?: string;
}

export function Kbd({ children, className }: KbdProps) {
  return (
    <kbd
      className={cn(
        'inline-flex h-[18px] min-w-[18px] items-center justify-center rounded-[4px] border border-line bg-elevated px-1 font-sans text-[10px] font-medium leading-none text-muted',
        className,
      )}
    >
      {children}
    </kbd>
  );
}
