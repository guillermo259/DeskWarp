import logoUrl from '@/assets/deskwarp.png';
import { cn } from '@/utils';

interface LogoProps {
  size?: number;
  alt?: string;
  className?: string;
}

export function Logo({ size = 28, alt = '', className }: LogoProps) {
  return (
    <img
      src={logoUrl}
      width={size}
      height={size}
      alt={alt}
      draggable={false}
      className={cn('shrink-0 border border-line object-cover', className)}
      style={{ borderRadius: Math.max(6, Math.round(size * 0.22)) }}
    />
  );
}
