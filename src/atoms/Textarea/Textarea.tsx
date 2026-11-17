import { forwardRef } from 'react';
import type { TextareaHTMLAttributes } from 'react';
import { cn } from '@/utils';

export const Textarea = forwardRef<
  HTMLTextAreaElement,
  TextareaHTMLAttributes<HTMLTextAreaElement>
>(function Textarea({ className, ...props }, ref) {
  return (
    <textarea
      ref={ref}
      className={cn(
        'min-h-[96px] w-full resize-y rounded-sm border border-line bg-surface px-3 py-2 text-body leading-relaxed text-ink transition-colors duration-fast placeholder:text-muted-soft focus:border-lime focus:outline-none focus:ring-2 focus:ring-lime/25 disabled:cursor-not-allowed disabled:opacity-50 aria-[invalid=true]:border-danger-border',
        className,
      )}
      {...props}
    />
  );
});
