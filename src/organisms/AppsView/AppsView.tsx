import type { AppView, WebAppConfig } from '@/types';
import { AppCard } from '@/organisms/AppCard';
import { AppListRow } from '@/organisms/AppListRow';

interface AppsViewProps {
  view: AppView;
  apps: WebAppConfig[];
  onLaunch: (app: WebAppConfig) => void;
  onEdit: (app: WebAppConfig) => void;
  onShortcut: (app: WebAppConfig) => void;
  onDelete: (app: WebAppConfig) => void;
}

export function AppsView({ view, apps, ...handlers }: AppsViewProps) {
  if (view === 'list') {
    return (
      <ul className="overflow-hidden rounded-md border border-line bg-surface">
        {apps.map((app) => (
          <AppListRow key={app.id} app={app} {...handlers} />
        ))}
      </ul>
    );
  }

  return (
    <div className="grid grid-cols-[repeat(auto-fill,minmax(248px,1fr))] gap-3">
      {apps.map((app) => (
        <AppCard key={app.id} app={app} {...handlers} />
      ))}
    </div>
  );
}
