import { forwardRef } from 'react';
import type { InputHTMLAttributes } from 'react';
import { cn } from '@/utils';

export const Input = forwardRef<HTMLInputElement, InputHTMLAttributes<HTMLInputElement>>(
  function Input({ className, ...props }, ref) {
    return (
      <input
        ref={ref}
        className={cn(
          'h-9 w-full rounded-sm border border-line bg-surface px-3 text-body text-ink transition-colors duration-fast placeholder:text-muted-soft focus:border-lime focus:outline-none focus:ring-2 focus:ring-lime/25 disabled:cursor-not-allowed disabled:opacity-50 aria-[invalid=true]:border-danger-border',
          className,
        )}
        {...props}
      />
    );
  },
);
