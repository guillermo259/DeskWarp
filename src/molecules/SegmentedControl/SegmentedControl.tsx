import type { LucideIcon } from 'lucide-react';
import { Icon } from '@/atoms';
import { cn } from '@/utils';

export interface SegmentedOption<T extends string> {
  value: T;
  label: string;
  icon: LucideIcon;
}

interface SegmentedControlProps<T extends string> {
  value: T;
  options: SegmentedOption<T>[];
  onChange: (value: T) => void;
  ariaLabel: string;
}

export function SegmentedControl<T extends string>({
  value,
  options,
  onChange,
  ariaLabel,
}: SegmentedControlProps<T>) {
  return (
    <div
      role="group"
      aria-label={ariaLabel}
      className="inline-flex h-8 shrink-0 items-center gap-0.5 rounded-sm border border-line bg-surface p-0.5"
    >
      {options.map((option) => {
        const selected = option.value === value;
        return (
          <button
            key={option.value}
            type="button"
            title={option.label}
            aria-label={option.label}
            aria-pressed={selected}
            onClick={() => onChange(option.value)}
            className={cn(
              'inline-flex h-7 w-8 items-center justify-center rounded-[4px] transition-colors duration-fast focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-lime focus-visible:ring-offset-1 focus-visible:ring-offset-surface',
              selected ? 'bg-elevated text-ink shadow-card' : 'text-muted hover:text-ink',
            )}
          >
            <Icon icon={option.icon} size={15} />
          </button>
        );
      })}
    </div>
  );
}
