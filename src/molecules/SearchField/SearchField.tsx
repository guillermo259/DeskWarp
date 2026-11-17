import { Search } from 'lucide-react';
import type { RefObject } from 'react';
import { Icon, Input, Kbd } from '@/atoms';

interface SearchFieldProps {
  value: string;
  onChange: (value: string) => void;
  inputRef?: RefObject<HTMLInputElement>;
  shortcut?: string;
  placeholder?: string;
}

export function SearchField({
  value,
  onChange,
  inputRef,
  shortcut,
  placeholder = 'Buscar aplicaciones',
}: SearchFieldProps) {
  return (
    <div role="search" className="relative w-full">
      <span className="pointer-events-none absolute left-2.5 top-1/2 -translate-y-1/2 text-muted">
        <Icon icon={Search} size={14} />
      </span>
      <Input
        ref={inputRef}
        type="text"
        value={value}
        onChange={(event) => onChange(event.target.value)}
        placeholder={placeholder}
        aria-label="Buscar aplicaciones"
        aria-keyshortcuts="Control+K Meta+K"
        spellCheck={false}
        autoComplete="off"
        className="h-8 pl-8 pr-12"
      />
      {shortcut ? (
        <span className="pointer-events-none absolute right-2 top-1/2 hidden -translate-y-1/2 sm:block">
          <Kbd>{shortcut}</Kbd>
        </span>
      ) : null}
    </div>
  );
}
