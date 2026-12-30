import type { ReactNode, RefObject } from 'react';
import { StatusBar, Toolbar } from '@/organisms';
import type { AppView, UpdateStatus } from '@/types';

interface DashboardTemplateProps {
  query: string;
  onQueryChange: (value: string) => void;
  searchRef: RefObject<HTMLInputElement>;
  view: AppView;
  onViewChange: (view: AppView) => void;
  onNew: () => void;
  searchShortcut: string;
  count: number;
  closeOnLaunch: boolean;
  onCloseOnLaunchChange: (enabled: boolean) => void;
  onOpenData: () => void;
  updates: UpdateStatus | null;
  checkingUpdates: boolean;
  onCheckUpdates: () => void;
  onUpdateNoticesChange: (enabled: boolean) => void;
  children: ReactNode;
}

export function DashboardTemplate({
  query,
  onQueryChange,
  searchRef,
  view,
  onViewChange,
  onNew,
  searchShortcut,
  count,
  closeOnLaunch,
  onCloseOnLaunchChange,
  onOpenData,
  updates,
  checkingUpdates,
  onCheckUpdates,
  onUpdateNoticesChange,
  children,
}: DashboardTemplateProps) {
  return (
    <div className="flex h-screen min-h-0 flex-col bg-canvas">
      <Toolbar
        query={query}
        onQueryChange={onQueryChange}
        searchRef={searchRef}
        view={view}
        onViewChange={onViewChange}
        onNew={onNew}
        searchShortcut={searchShortcut}
      />
      <main className="min-h-0 flex-1 overflow-y-auto">
        <div className="mx-auto w-full max-w-[1180px] px-6 py-8 lg:px-8">{children}</div>
      </main>
      <StatusBar
        count={count}
        onOpenData={onOpenData}
        closeOnLaunch={closeOnLaunch}
        onCloseOnLaunchChange={onCloseOnLaunchChange}
        updates={updates}
        checkingUpdates={checkingUpdates}
        onCheckUpdates={onCheckUpdates}
        onUpdateNoticesChange={onUpdateNoticesChange}
      />
    </div>
  );
}
