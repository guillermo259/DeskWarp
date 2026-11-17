import { Loader2 } from 'lucide-react';
import { cn } from '@/utils';

interface SpinnerProps {
  size?: number;
  className?: string;
}

export function Spinner({ size = 14, className }: SpinnerProps) {
  return (
    <Loader2
      size={size}
      strokeWidth={2}
      className={cn('shrink-0 animate-spin', className)}
      aria-hidden="true"
    />
  );
}
