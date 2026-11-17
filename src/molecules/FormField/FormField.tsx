import { AlertCircle } from 'lucide-react';
import type { ReactNode } from 'react';
import { Icon, Label } from '@/atoms';
import { cn } from '@/utils';

interface FormFieldProps {
  label: string;
  htmlFor: string;
  hint?: string;
  error?: string;
  children: ReactNode;
  className?: string;
}

export function FormField({
  label,
  htmlFor,
  hint,
  error,
  children,
  className,
}: FormFieldProps) {
  return (
    <div className={cn('space-y-1.5', className)}>
      <div className="flex items-baseline justify-between gap-3">
        <Label htmlFor={htmlFor}>{label}</Label>
        {hint ? <span className="text-caption text-muted-soft">{hint}</span> : null}
      </div>
      {children}
      {error ? (
        <p
          id={`${htmlFor}-error`}
          role="alert"
          className="flex items-start gap-1.5 text-caption text-danger-text"
        >
          <Icon icon={AlertCircle} size={12} className="mt-px" />
          <span>{error}</span>
        </p>
      ) : null}
    </div>
  );
}
