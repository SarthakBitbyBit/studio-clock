import { useCallback, useEffect, useState } from 'react';
import { Plus, SlidersHorizontal } from 'lucide-react';
import { registerSW } from 'virtual:pwa-register';
import { getMondayWeekKey } from './lib/date';
import { getCurrentRoadmapWeek, getDueReviews } from './lib/roadmapEngine';
import { useNow } from './hooks/useNow';
import { useStudioStore } from './hooks/useStudioStore';
import type {
  CustomMetric,
  DepartmentId,
  Shift,
  SyncStatus,
  TabId,
} from './types';
import { ActiveShiftBanner } from './components/ActiveShiftBanner';
import { AuthGateScreen } from './components/AuthGateModal';
import { ClockInModal } from './components/ClockInModal';
import { CustomMetricModal } from './components/CustomMetricModal';
import { DepartmentTargetModal } from './components/DepartmentTargetModal';
import { FridayLockModal } from './components/FridayLockModal';
import { HoursCardSettingsModal } from './components/HoursCardSettingsModal';
import { NavShell } from './components/NavShell';
import { SettingsModal } from './components/SettingsModal';
import { ShiftEditModal } from './components/ShiftEditModal';
import { WrapUpModal } from './components/WrapUpModal';
import { CalendarView } from './views/CalendarView';
import { CareerHubView } from './views/CareerHubView';
import { DashboardView } from './views/DashboardView';
import { ReviewView } from './views/ReviewView';
import { RoadmapView } from './views/RoadmapView';
import { StatsView } from './views/StatsView';

const SYNC_LABELS: Record<SyncStatus, string> = {
  synced: 'Synced',
  syncing: 'Syncing...',
  offline: 'Offline',
  local: 'Offline',
};

const TAB_TITLES: Record<TabId, string> = {
  dashboard: 'Studio',
  roadmap: '104-Week Plan',
  review: 'Reviews',
  hub: 'Career Hub',
  calendar: 'History',
  stats: 'Stats',
};

export function App() {
  const store = useStudioStore();
  const hasRunningShift = Boolean(store.data.activeShift && !store.data.activeShift.isPaused);
  const nowMs = useNow(hasRunningShift);

  const [activeTab, setActiveTab] = useState<TabId>('dashboard');
  const [hubSection, setHubSection] = useState<
    'projects' | 'opportunities' | 'learning' | 'network' | 'finance'
  >('projects');
  const [calendarJumpDate, setCalendarJumpDate] = useState<string | null>(null);

  // Modals state
  const [clockInOpen, setClockInOpen] = useState(false);
  const [clockInDept, setClockInDept] = useState<DepartmentId>('writers_room');
  const [wrapUpOpen, setWrapUpOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [fridayLockOpen, setFridayLockOpen] = useState(false);
  const [hoursModalOpen, setHoursModalOpen] = useState(false);
  const [editingDeptTarget, setEditingDeptTarget] = useState<DepartmentId | null>(null);
  const [metricModalOpen, setMetricModalOpen] = useState(false);
  const [editingMetric, setEditingMetric] = useState<CustomMetric | null>(null);
  const [shiftModalOpen, setShiftModalOpen] = useState(false);
  const [editingShift, setEditingShift] = useState<Shift | null>(null);
  const [manualShiftDate, setManualShiftDate] = useState<string | undefined>(undefined);

  useEffect(() => {
    try {
      registerSW({ immediate: true });
    } catch {
      // Service worker unavailable in dev or restricted browser context
    }
  }, []);

  const openClockIn = useCallback(
    (dept: DepartmentId = 'writers_room') => {
      if (store.data.activeShift) {
        setWrapUpOpen(true);
        return;
      }
      setClockInDept(dept);
      setClockInOpen(true);
    },
    [store.data.activeShift],
  );

  const handleStartTaskShift = useCallback(
    async (deptId: DepartmentId, objective: string, roadmapTaskId: string) => {
      if (store.data.activeShift) {
        setWrapUpOpen(true);
        return;
      }
      await store.startShift(deptId, objective, roadmapTaskId);
    },
    [store],
  );

  const handleSelectHeatmapDate = useCallback((dateKey: string) => {
    setCalendarJumpDate(dateKey);
    setActiveTab('calendar');
  }, []);

  const clearCalendarJumpDate = useCallback(() => {
    setCalendarJumpDate(null);
  }, []);

  if (!store.authReady) {
    return (
      <div className="flex min-h-[100dvh] items-center justify-center bg-[#060608]">
        <div className="h-8 w-8 animate-spin rounded-full border-2 border-[#2C2C30] border-t-white" />
      </div>
    );
  }

  if (store.isFirebaseConfigured && !store.user && !store.localMode) {
    return (
      <AuthGateScreen
        authError={store.authError}
        onSignIn={store.handleSignIn}
        onContinueLocally={store.continueLocally}
      />
    );
  }

  const weekKey = getMondayWeekKey(nowMs);
  const currentLock = store.data.weeklyLocks[weekKey];
  const { week: currentRoadmapWeek } = getCurrentRoadmapWeek(nowMs);
  const dueReviews = getDueReviews(
    currentRoadmapWeek,
    store.data.roadmapProgress[currentRoadmapWeek.weekKey],
    store.data.dailyCheckIns,
    store.data.reviews,
    store.data.structuredReviews,
    nowMs,
  );

  const syncDotClass =
    store.syncStatus === 'synced'
      ? 'bg-white/90'
      : store.syncStatus === 'syncing'
        ? 'animate-pulse bg-white'
        : 'border border-[#636368] bg-transparent';

  return (
    <div className="min-h-[100dvh] bg-[#060608] text-white">
      <NavShell
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        onOpenSettings={() => setSettingsOpen(true)}
        syncStatus={store.syncStatus}
        dueReviewCount={dueReviews.pendingCount}
      />

      <main className="mx-auto max-w-4xl px-4 pb-28 pt-5 sm:px-6 sm:pt-7 lg:pb-14 lg:pl-[104px] lg:pr-8 lg:pt-10">
        <header className="mb-5 flex items-center justify-between gap-4 sm:mb-6">
          <div className="flex min-w-0 items-baseline gap-3">
            <h1 className="truncate text-[32px] font-extrabold leading-none tracking-[-0.035em] text-white sm:text-[36px]">
              {TAB_TITLES[activeTab]}
            </h1>
            <span
              className="inline-flex shrink-0 items-center gap-1.5 text-[11.5px] font-medium text-[#8E8E93]"
              aria-live="polite"
            >
              <span className={`h-1.5 w-1.5 rounded-full ${syncDotClass}`} aria-hidden="true" />
              {SYNC_LABELS[store.syncStatus]}
            </span>
          </div>

          <div className="flex shrink-0 items-center gap-2.5">
            <button
              type="button"
              onClick={() => setSettingsOpen(true)}
              aria-label="Open settings"
              title="Settings"
              className="icon-circle-btn"
            >
              <SlidersHorizontal className="h-[19px] w-[19px]" strokeWidth={1.85} />
            </button>
            <button
              type="button"
              onClick={() => openClockIn('writers_room')}
              aria-label="Quick clock in"
              title={store.data.activeShift ? 'Clock out active shift' : 'Start shift'}
              className="icon-circle-btn"
            >
              <Plus className="h-[21px] w-[21px]" strokeWidth={1.85} />
            </button>
          </div>
        </header>

        {store.data.activeShift && (
          <ActiveShiftBanner
            shift={store.data.activeShift}
            nowMs={nowMs}
            onTogglePause={() => void store.togglePauseShift()}
            onClockOut={() => setWrapUpOpen(true)}
          />
        )}

        {activeTab === 'dashboard' && (
          <DashboardView
            data={store.data}
            nowMs={nowMs}
            onStartDepartmentShift={openClockIn}
            onStartTaskShift={handleStartTaskShift}
            onToggleRoadmapTask={store.toggleRoadmapTask}
            onSkipRoadmapTask={store.skipRoadmapTask}
            onSelectWeekTier={store.setWeekTier}
            onCollapseWeekFallback={store.collapseWeekToFallback}
            onEditDepartmentTarget={(deptId) => setEditingDeptTarget(deptId)}
            onEditHoursCard={() => setHoursModalOpen(true)}
            onEditFridayLock={() => setFridayLockOpen(true)}
            onToggleFridayShipped={(wk) => void store.toggleWeeklyLockShipped(wk)}
            onOpenSettings={() => setSettingsOpen(true)}
            onOpenReview={() => setActiveTab('review')}
            onOpenRoadmap={() => setActiveTab('roadmap')}
            onOpenFinance={() => {
              setHubSection('finance');
              setActiveTab('hub');
            }}
            onAddCustomMetric={() => {
              setEditingMetric(null);
              setMetricModalOpen(true);
            }}
            onOpenCustomMetric={(metric) => {
              setEditingMetric(metric);
              setMetricModalOpen(true);
            }}
            onSelectHeatmapDate={handleSelectHeatmapDate}
          />
        )}

        {activeTab === 'roadmap' && (
          <RoadmapView
            roadmapProgress={store.data.roadmapProgress}
            nowMs={nowMs}
            hasActiveShift={Boolean(store.data.activeShift)}
            onSelectTier={store.setWeekTier}
            onSetLoadOverride={store.setWeekLoadOverride}
            onToggleTask={store.toggleRoadmapTask}
            onStartTaskShift={handleStartTaskShift}
          />
        )}

        {activeTab === 'review' && (
          <ReviewView
            data={store.data}
            nowMs={nowMs}
            onSaveReview={store.saveReview}
            onDeleteReview={store.deleteReview}
            onSaveDailyCheckIn={store.saveDailyCheckIn}
            onSaveStructuredReview={store.saveStructuredReview}
            onSaveGateOutcome={store.saveWeekGateOutcome}
          />
        )}

        {activeTab === 'hub' && (
          <CareerHubView
            key={hubSection}
            data={store.data}
            nowMs={nowMs}
            initialSection={hubSection}
            onSaveOpportunityStatus={store.saveOpportunityStatus}
            onToggleResource={store.toggleCompletedResource}
            onSaveContact={store.saveNetworkContact}
            onDeleteContact={store.deleteNetworkContact}
            onSaveFinanceEntry={store.saveFinanceEntry}
            onDeleteFinanceEntry={store.deleteFinanceEntry}
          />
        )}

        {activeTab === 'calendar' && (
          <CalendarView
            shifts={store.data.shifts}
            customMetrics={store.data.customMetrics}
            initialSelectedDate={calendarJumpDate}
            onClearInitialDate={clearCalendarJumpDate}
            onEditShift={(shift) => {
              setEditingShift(shift);
              setManualShiftDate(undefined);
              setShiftModalOpen(true);
            }}
            onAddManualShift={(dateKey) => {
              setEditingShift(null);
              setManualShiftDate(dateKey);
              setShiftModalOpen(true);
            }}
          />
        )}

        {activeTab === 'stats' && (
          <StatsView
            data={store.data}
            nowMs={nowMs}
            onOpenSettings={() => setSettingsOpen(true)}
          />
        )}
      </main>

      <ClockInModal
        open={clockInOpen}
        initialDepartmentId={clockInDept}
        hasActiveShift={Boolean(store.data.activeShift)}
        onClose={() => setClockInOpen(false)}
        onStart={(dept, obj) => store.startShift(dept, obj, null)}
      />

      <WrapUpModal
        open={wrapUpOpen}
        shift={store.data.activeShift}
        nowMs={nowMs}
        customMetrics={store.data.customMetrics}
        onClose={() => setWrapUpOpen(false)}
        onSave={store.completeActiveShift}
        onDiscard={store.discardActiveShift}
      />

      <FridayLockModal
        open={fridayLockOpen}
        weekKey={weekKey}
        lock={currentLock}
        suggestedTitle={currentRoadmapWeek.deliverable}
        suggestedNote={currentRoadmapWeek.doneWhen}
        onClose={() => setFridayLockOpen(false)}
        onSave={store.saveWeeklyLock}
      />

      <HoursCardSettingsModal
        open={hoursModalOpen}
        range={store.data.settings.hoursCardRange ?? 'week'}
        onClose={() => setHoursModalOpen(false)}
        onSelectRange={(range) => store.saveSettings({ hoursCardRange: range })}
        onOpenFullSettings={() => setSettingsOpen(true)}
      />

      <DepartmentTargetModal
        open={Boolean(editingDeptTarget)}
        departmentId={editingDeptTarget}
        targets={store.data.settings.departmentTargets}
        weeklyGoalHours={store.data.settings.weeklyGoalHours}
        onClose={() => setEditingDeptTarget(null)}
        onSaveTarget={(deptId, pct) =>
          store.saveSettings({
            departmentTargets: {
              ...store.data.settings.departmentTargets,
              [deptId]: pct,
            },
          })
        }
        onOpenFullSettings={() => setSettingsOpen(true)}
      />

      <CustomMetricModal
        open={metricModalOpen}
        metric={editingMetric}
        onClose={() => setMetricModalOpen(false)}
        onSave={store.saveCustomMetric}
        onAdjust={store.adjustCustomMetric}
        onDelete={store.deleteCustomMetric}
      />

      <ShiftEditModal
        open={shiftModalOpen}
        shift={editingShift}
        defaultDateKey={manualShiftDate}
        customMetrics={store.data.customMetrics}
        onClose={() => setShiftModalOpen(false)}
        onSave={store.saveShift}
        onDelete={store.deleteShift}
      />

      <SettingsModal
        open={settingsOpen}
        settings={store.data.settings}
        user={store.user}
        isFirebaseConfigured={store.isFirebaseConfigured}
        localDraftCount={store.localDraftCount}
        onClose={() => setSettingsOpen(false)}
        onSaveSettings={store.saveSettings}
        onExportBackup={store.exportBackup}
        onImportBackup={store.importBackup}
        onSignIn={store.handleSignIn}
        onSignOut={store.handleSignOut}
        onImportLocalToCloud={store.importLocalDataToCloud}
      />
    </div>
  );
}

export default App;
