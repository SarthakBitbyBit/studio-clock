import {
  BarChart3,
  Briefcase,
  Calendar,
  Compass,
  LayoutGrid,
  MessageSquare,
  SlidersHorizontal,
} from 'lucide-react';
import type { SyncStatus, TabId } from '../types';

interface NavShellProps {
  activeTab: TabId;
  onSelectTab: (tab: TabId) => void;
  onOpenSettings: () => void;
  syncStatus: SyncStatus;
  dueReviewCount?: number;
}

const NAV_ITEMS: Array<{ id: TabId; label: string; Icon: typeof LayoutGrid }> = [
  { id: 'dashboard', label: 'Studio', Icon: LayoutGrid },
  { id: 'roadmap', label: '104-Week Plan', Icon: Compass },
  { id: 'review', label: 'Reviews', Icon: MessageSquare },
  { id: 'hub', label: 'Career Hub', Icon: Briefcase },
  { id: 'calendar', label: 'History', Icon: Calendar },
  { id: 'stats', label: 'Stats', Icon: BarChart3 },
];

export function NavShell({
  activeTab,
  onSelectTab,
  onOpenSettings,
  syncStatus,
  dueReviewCount = 0,
}: NavShellProps) {
  const dotClass =
    syncStatus === 'synced'
      ? 'bg-white'
      : syncStatus === 'syncing'
        ? 'bg-white/80 animate-pulse'
        : syncStatus === 'offline'
          ? 'border border-[#636368] bg-transparent'
          : 'bg-[#8E8E93]';

  return (
    <>
      {/* Desktop slim left vertical icon rail */}
      <aside
        aria-label="Primary navigation"
        className="fixed inset-y-0 left-0 z-30 hidden w-[72px] flex-col items-center justify-between border-r border-white/[0.06] bg-[#060608] py-7 lg:flex"
      >
        <button
          type="button"
          onClick={() => onSelectTab('dashboard')}
          aria-label="Studio Clock home"
          className="group flex h-10 w-10 items-center justify-center rounded-2xl border border-white/[0.08] bg-[#161619] transition-colors hover:border-white/20"
        >
          <svg width="22" height="22" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <circle cx="12" cy="12" r="8.2" stroke="#2C2C30" strokeWidth="2.4" />
            <path
              d="M 12 3.8 A 8.2 8.2 0 1 1 4.4 15.1"
              stroke="#FFFFFF"
              strokeWidth="2.4"
              strokeLinecap="round"
            />
            <circle cx="12" cy="12" r="1.6" fill="#FFFFFF" />
          </svg>
        </button>

        <nav className="flex flex-col items-center gap-2.5">
          {NAV_ITEMS.map(({ id, label, Icon }) => {
            const active = activeTab === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => onSelectTab(id)}
                aria-label={label}
                aria-current={active ? 'page' : undefined}
                title={label}
                className={[
                  'relative flex h-11 w-11 items-center justify-center rounded-2xl transition-all duration-150',
                  active
                    ? 'bg-white/[0.07] text-white'
                    : 'text-[#6E6E73] hover:bg-white/[0.04] hover:text-[#D1D1D6]',
                ].join(' ')}
              >
                <Icon className="h-[21px] w-[21px]" strokeWidth={active ? 2.1 : 1.75} />
                {id === 'review' && dueReviewCount > 0 && (
                  <span
                    className="absolute right-2 top-2 h-2 w-2 rounded-full bg-white"
                    aria-hidden="true"
                  />
                )}
              </button>
            );
          })}
        </nav>

        <div className="flex flex-col items-center gap-3">
          <span
            className={`h-2 w-2 rounded-full ${dotClass}`}
            title={`Status: ${syncStatus}`}
            aria-label={`Sync status: ${syncStatus}`}
          />
          <button
            type="button"
            onClick={onOpenSettings}
            aria-label="Settings"
            title="Settings"
            className="flex h-10 w-10 items-center justify-center rounded-2xl text-[#6E6E73] transition-colors hover:bg-white/[0.05] hover:text-white"
          >
            <SlidersHorizontal className="h-[19px] w-[19px]" strokeWidth={1.75} />
          </button>
        </div>
      </aside>

      {/* Mobile fixed bottom navigation bar */}
      <nav
        aria-label="Primary navigation"
        className="safe-pb fixed inset-x-0 bottom-0 z-30 border-t border-white/[0.06] bg-[#060608]/95 backdrop-blur-md lg:hidden"
      >
        <div className="mx-auto grid h-[64px] max-w-lg grid-cols-6 items-center px-1">
          {NAV_ITEMS.map(({ id, label, Icon }) => {
            const active = activeTab === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => onSelectTab(id)}
                aria-label={label}
                aria-current={active ? 'page' : undefined}
                className={[
                  'relative flex h-full flex-col items-center justify-center transition-colors duration-150',
                  active ? 'text-white' : 'text-[#6E6E73] hover:text-[#AEAEB2]',
                ].join(' ')}
              >
                <Icon className="h-[21px] w-[21px]" strokeWidth={active ? 2.15 : 1.75} />
                {id === 'review' && dueReviewCount > 0 && (
                  <span
                    className="absolute right-3 top-3 h-1.5 w-1.5 rounded-full bg-white"
                    aria-hidden="true"
                  />
                )}
              </button>
            );
          })}
        </div>
      </nav>
    </>
  );
}
