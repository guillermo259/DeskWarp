import { LayoutGrid, List, Plus } from 'lucide-react';
import type { RefObject } from 'react';
import { Button, Icon, Logo } from '@/atoms';
import { SearchField, SegmentedControl } from '@/molecules';
import type { SegmentedOption } from '@/molecules';
import type { AppView } from '@/types';

const viewOptions: SegmentedOption<AppView>[] = [
  { value: 'grid', label: 'Vista de cuadrícula', icon: LayoutGrid },
  { value: 'list', label: 'Vista de lista', icon: List },
];

interface ToolbarProps {
  query: string;
  onQueryChange: (value: string) => void;
  searchRef: RefObject<HTMLInputElement>;
  view: AppView;
  onViewChange: (view: AppView) => void;
  onNew: () => void;
  searchShortcut: string;
}

export function Toolbar({
  query,
  onQueryChange,
  searchRef,
  view,
  onViewChange,
  onNew,
  searchShortcut,
}: ToolbarProps) {
  return (
    <header className="flex h-[52px] shrink-0 items-center gap-4 border-b border-line px-4">
      <div className="flex shrink-0 items-center gap-2">
        <Logo size={24} />
        <span className="text-body font-semibold tracking-[-0.01em] text-ink">DeskWarp</span>
      </div>

      <div className="flex min-w-0 flex-1 justify-center px-2">
        <div className="w-full max-w-[300px]">
          <SearchField
            value={query}
            onChange={onQueryChange}
            inputRef={searchRef}
            shortcut={searchShortcut}
          />
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-2">
        <SegmentedControl
          value={view}
          options={viewOptions}
          onChange={onViewChange}
          ariaLabel="Vista de aplicaciones"
        />
        <Button variant="primary" size="sm" onClick={onNew}>
          <Icon icon={Plus} size={14} />
          <span className="hidden sm:inline">Nueva WebApp</span>
          <span className="sm:hidden">Nueva</span>
        </Button>
      </div>
    </header>
  );
}
