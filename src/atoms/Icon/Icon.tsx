import type { LucideIcon } from 'lucide-react';
import { cn } from '@/utils';

interface IconProps {
  icon: LucideIcon;
  size?: number;
  strokeWidth?: number;
  className?: string;
}

export function Icon({ icon: LucideComponent, size = 16, strokeWidth = 1.75, className }: IconProps) {
  return (
    <LucideComponent
      size={size}
      strokeWidth={strokeWidth}
      className={cn('shrink-0', className)}
      aria-hidden="true"
    />
  );
}
