import { Check, Plus, SlidersHorizontal } from 'lucide-react';
import {
  formatHoursNumber,
  formatNumberCompact,
  formatRelativeTime,
  getFridayDueLabel,
  getMondayWeekKey,
  toDateKey,
} from '../lib/date';
import {
  getCurrentRoadmapWeek,
  getDueReviews,
  getMonthKeyFromWeek,
  getTodaysTaskQueue,
  summarizeMonthFinance,
} from '../lib/roadmapEngine';
import {
  buildDailyShiftMap,
  computeDepartmentSplits,
  filterShiftsByRange,
  getHoursCardLabel,
  getLatestShiftTimestamp,
  sumDurationMs,
} from '../lib/stats';
import type {
  CapacityTier,
  CustomMetric,
  DepartmentId,
  StudioDataSnapshot,
} from '../types';
import { Heatmap } from '../components/Heatmap';
import { Ring } from '../components/Ring';
import { TodaysMissionCard } from '../components/TodaysMissionCard';

interface DashboardViewProps {
  data: StudioDataSnapshot;
  nowMs: number;
  onStartDepartmentShift: (departmentId: DepartmentId) => void;
  onStartTaskShift: (
    departmentId: DepartmentId,
    objective: string,
    roadmapTaskId: string,
  ) => Promise<void> | void;
  onToggleRoadmapTask: (
    weekKey: string,
    taskId: string,
    forceDone?: boolean,
  ) => Promise<void> | void;
  onSkipRoadmapTask: (weekKey: string, taskId: string) => Promise<void> | void;
  onSelectWeekTier: (weekKey: string, tier: CapacityTier) => Promise<void> | void;
  onCollapseWeekFallback: (weekKey: string) => Promise<void> | void;
  onEditDepartmentTarget: (departmentId: DepartmentId) => void;
  onEditHoursCard: () => void;
  onEditFridayLock: () => void;
  onToggleFridayShipped: (weekKey: string) => void;
  onOpenSettings: () => void;
  onOpenReview: () => void;
  onOpenRoadmap: () => void;
  onOpenFinance: () => void;
  onAddCustomMetric: () => void;
  onOpenCustomMetric: (metric: CustomMetric) => void;
  onSelectHeatmapDate: (dateKey: string) => void;
}

export function DashboardView({
  data,
  nowMs,
  onStartDepartmentShift,
  onStartTaskShift,
  onToggleRoadmapTask,
  onSkipRoadmapTask,
  onSelectWeekTier,
  onCollapseWeekFallback,
  onEditDepartmentTarget,
  onEditHoursCard,
  onEditFridayLock,
  onToggleFridayShipped,
  onOpenSettings,
  onOpenReview,
  onOpenRoadmap,
  onOpenFinance,
  onAddCustomMetric,
  onOpenCustomMetric,
  onSelectHeatmapDate,
}: DashboardViewProps) {
  const { shifts, weeklyLocks, customMetrics, settings } = data;
  const weekKey = getMondayWeekKey(nowMs);
  const currentLock = weeklyLocks[weekKey];

  const { week: roadmapWeek, status: roadmapStatus } = getCurrentRoadmapWeek(nowMs);
  const roadmapProg = data.roadmapProgress[roadmapWeek.weekKey];
  const queue = getTodaysTaskQueue(roadmapWeek, roadmapProg, nowMs);
  const dueReviews = getDueReviews(
    roadmapWeek,
    roadmapProg,
    data.dailyCheckIns,
    data.reviews,
    data.structuredReviews,
    nowMs,
  );
  const activeMonthKey = toDateKey(nowMs).slice(0, 7) || getMonthKeyFromWeek(roadmapWeek);
  const monthFin = summarizeMonthFinance(data.financeEntries, activeMonthKey);

  const weekShifts = filterShiftsByRange(shifts, 'week', nowMs);
  const last7Shifts = filterShiftsByRange(shifts, '7d', nowMs);
  const hoursRange = settings.hoursCardRange ?? 'week';
  const hoursCardShifts = filterShiftsByRange(shifts, hoursRange, nowMs);

  const hoursCardMs = sumDurationMs(hoursCardShifts);
  const last7Ms = sumDurationMs(last7Shifts);
  const effectiveGoalHours = queue.targetHours > 0 ? queue.targetHours : settings.weeklyGoalHours;
  const weeklyGoalMs = Math.max(1, effectiveGoalHours) * 3600000;
  const weeklyGoalPct = Math.min(100, Math.round((sumDurationMs(weekShifts) / weeklyGoalMs) * 100));
  const latestShiftAt = getLatestShiftTimestamp(shifts);
  const dailyMap = buildDailyShiftMap(shifts);

  const weekSplits = computeDepartmentSplits(weekShifts, settings, 1);
  const writersSplit = weekSplits[0];
  const otherSplits = weekSplits.slice(1);
  const otherOrderClasses = ['order-5', 'order-6', 'order-7'] as const;

  const fridayTitle = currentLock?.title?.trim() || roadmapWeek.deliverable || 'Friday Lock';
  const fridaySubtitle = getFridayDueLabel(
    weekKey,
    currentLock?.shipped ?? false,
    currentLock?.shippedAt,
    nowMs,
  );
  const weekProgressRatio = currentLock?.shipped
    ? 1
    : Math.min(1, sumDurationMs(weekShifts) / weeklyGoalMs);

  const renderDeptCard = (
    split: (typeof weekSplits)[number],
    orderClass: string,
  ) => (
    <div
      key={split.department.id}
      className={`bento-card-interactive relative min-h-[172px] sm:min-h-[180px] ${orderClass}`}
    >
      <button
        type="button"
        onClick={() => onStartDepartmentShift(split.department.id)}
        aria-label={`Start ${split.department.name} shift`}
        className="flex h-full w-full flex-col justify-between p-5 text-left"
      >
        <Ring
          progress={split.progressRatio}
          value={split.shiftCount}
          size={64}
          strokeWidth={4.2}
        />

        <div className="mt-5">
          <div className="truncate text-[16px] font-semibold tracking-[-0.015em] text-white">
            {split.department.name}
          </div>
          <div className="tabular-nums mt-0.5 text-[13px] text-[#8E8E93]">
            Target {split.targetPct}%
          </div>
        </div>
      </button>

      <button
        type="button"
        onClick={() => onEditDepartmentTarget(split.department.id)}
        aria-label={`Edit ${split.department.name} target`}
        title={`Edit ${split.department.name} target`}
        className="absolute right-3.5 top-3.5 z-10 flex h-8 w-8 items-center justify-center rounded-full text-[#636368] transition-colors hover:bg-white/[0.06] hover:text-white"
      >
        <SlidersHorizontal className="h-[17px] w-[17px]" strokeWidth={1.85} />
      </button>
    </div>
  );

  return (
    <div className="space-y-4">
      <TodaysMissionCard
        week={roadmapWeek}
        status={roadmapStatus}
        progress={roadmapProg}
        queue={queue}
        dueReviews={dueReviews}
        monthExpenseInr={monthFin.expenseInr}
        hasActiveShift={Boolean(data.activeShift)}
        onStartTaskShift={onStartTaskShift}
        onToggleTask={onToggleRoadmapTask}
        onSkipTask={onSkipRoadmapTask}
        onSelectTier={onSelectWeekTier}
        onCollapseFallback={onCollapseWeekFallback}
        onOpenReview={onOpenReview}
        onOpenRoadmap={onOpenRoadmap}
        onOpenFinance={onOpenFinance}
      />

      <div className="grid grid-cols-2 gap-3.5 sm:gap-4 lg:grid-cols-4">
        {/* Row 1, Card 1: Writers' Room */}
        {renderDeptCard(writersSplit, 'order-1')}

        {/* Row 1, Card 2: Hours logged */}
        <div className="bento-card-interactive relative order-2 min-h-[172px] sm:min-h-[180px]">
          <button
            type="button"
            onClick={onEditHoursCard}
            aria-label="Change hours logged timeframe"
            className="flex h-full w-full flex-col justify-between p-5 text-left"
          >
            <div className="mt-4 flex items-baseline gap-1.5 pr-4">
              <span className="tabular-nums text-[44px] font-bold leading-none tracking-[-0.035em] text-white sm:text-[46px]">
                {formatHoursNumber(hoursCardMs)}
              </span>
              <span className="text-[17px] font-medium text-[#8E8E93]">hrs</span>
            </div>

            <div className="mt-5">
              <div className="truncate text-[16px] font-semibold tracking-[-0.015em] text-white">
                {getHoursCardLabel(hoursRange)}
              </div>
              <div className="mt-0.5 truncate text-[13px] text-[#8E8E93]">
                {formatRelativeTime(latestShiftAt, nowMs)}
              </div>
            </div>
          </button>

          <button
            type="button"
            onClick={onEditHoursCard}
            aria-label="Configure hours logged card"
            title="Configure hours logged"
            className="absolute right-3.5 top-3.5 z-10 flex h-8 w-8 items-center justify-center rounded-full text-[#636368] transition-colors hover:bg-white/[0.06] hover:text-white"
          >
            <SlidersHorizontal className="h-[17px] w-[17px]" strokeWidth={1.85} />
          </button>
        </div>

        {/* Row 2: Full-width Hero Card (3-Month Heatmap + Friday Lock) */}
        <section
          aria-label="Consistency heatmap and Friday Lock"
          className="bento-card order-3 col-span-2 flex flex-col justify-between p-5 sm:p-6 lg:col-span-2"
        >
          <Heatmap
            dailyMap={dailyMap}
            nowMs={nowMs}
            onSelectDate={onSelectHeatmapDate}
          />

          <div className="mt-5 flex items-center justify-between gap-3 border-t border-white/[0.05] pt-4">
            <div className="flex min-w-0 flex-1 items-center gap-3.5">
              <button
                type="button"
                onClick={() => onToggleFridayShipped(weekKey)}
                aria-label={
                  currentLock?.shipped
                    ? 'Mark Friday Lock as unshipped'
                    : 'Mark Friday Lock as shipped'
                }
                title={currentLock?.shipped ? 'Shipped (tap to undo)' : 'Tap to mark shipped'}
                className="shrink-0 transition-transform active:scale-95"
              >
                <Ring
                  progress={weekProgressRatio}
                  value={weekShifts.length}
                  size={48}
                  strokeWidth={3.8}
                />
              </button>

              <button
                type="button"
                onClick={onEditFridayLock}
                className="min-w-0 flex-1 text-left"
              >
                <div className="truncate text-[16px] font-semibold tracking-[-0.015em] text-white">
                  {fridayTitle}
                </div>
                <div className="mt-0.5 truncate text-[13px] text-[#8E8E93]">
                  {fridaySubtitle}
                </div>
              </button>
            </div>

            <div className="flex shrink-0 items-center gap-1">
              <button
                type="button"
                onClick={() => onToggleFridayShipped(weekKey)}
                aria-label={currentLock?.shipped ? 'Shipped' : 'Toggle shipped'}
                title={currentLock?.shipped ? 'Shipped' : 'Mark shipped'}
                className={[
                  'flex h-8 w-8 items-center justify-center rounded-full border transition-all duration-150',
                  currentLock?.shipped
                    ? 'border-white bg-white text-[#060608]'
                    : 'border-white/[0.12] bg-transparent text-[#636368] hover:border-white/30 hover:text-white',
                ].join(' ')}
              >
                <Check className="h-4 w-4" strokeWidth={2.5} />
              </button>
              <button
                type="button"
                onClick={onEditFridayLock}
                aria-label="Edit Friday Lock"
                title="Edit Friday Lock"
                className="flex h-8 w-8 items-center justify-center rounded-full text-[#636368] transition-colors hover:bg-white/[0.06] hover:text-white"
              >
                <SlidersHorizontal className="h-[17px] w-[17px]" strokeWidth={1.85} />
              </button>
            </div>
          </div>
        </section>

        {/* Row 3: Split two-tone horizontal Weekly Goal progress card */}
        <div className="order-4 col-span-2 lg:col-span-4">
          <div className="relative overflow-hidden rounded-[24px] border border-white/[0.06] bg-[#111114] shadow-[inset_0_1px_0_rgba(255,255,255,0.05)]">
            <div
              aria-hidden="true"
              className="pointer-events-none absolute inset-y-0 left-0 transition-[width] duration-500 ease-out"
              style={{
                width: `${weeklyGoalPct}%`,
                background: 'linear-gradient(180deg, #26262C 0%, #1C1C21 100%)',
                borderRight:
                  weeklyGoalPct > 0 && weeklyGoalPct < 100
                    ? '1px solid rgba(255,255,255,0.09)'
                    : 'none',
              }}
            />

            <div className="relative z-10 flex items-center justify-between gap-4 px-5 py-4 sm:px-6 sm:py-5">
              <div className="min-w-0">
                <div className="text-[16px] font-semibold tracking-[-0.015em] text-white">
                  Weekly goal ({queue.tier})
                </div>
                <div className="tabular-nums mt-0.5 text-[12.5px] text-[#8E8E93]">
                  This week · {weeklyGoalPct}% of {effectiveGoalHours} hrs (7d: {formatHoursNumber(last7Ms)}h)
                </div>
              </div>

              <div className="flex shrink-0 items-center gap-3">
                <div className="flex items-baseline gap-1.5">
                  <span className="tabular-nums text-[28px] font-bold leading-none tracking-[-0.03em] text-white sm:text-[32px]">
                    {formatHoursNumber(sumDurationMs(weekShifts))}
                  </span>
                  <span className="text-[15px] font-medium text-[#8E8E93]">hrs</span>
                </div>

                <button
                  type="button"
                  onClick={onOpenSettings}
                  aria-label="Edit weekly hour goal"
                  title="Edit weekly hour goal"
                  className="flex h-8 w-8 items-center justify-center rounded-full text-[#6E6E73] transition-colors hover:bg-white/[0.08] hover:text-white"
                >
                  <SlidersHorizontal className="h-[17px] w-[17px]" strokeWidth={1.85} />
                </button>
              </div>
            </div>
          </div>
        </div>

        {/* Row 4: Remaining department ring cards */}
        {otherSplits.map((split, idx) =>
          renderDeptCard(split, otherOrderClasses[idx] ?? 'order-7'),
        )}

        {/* Custom tracked counters */}
        {customMetrics.map((metric) => (
          <div
            key={metric.id}
            className="bento-card-interactive relative order-8 min-h-[172px] sm:min-h-[180px]"
          >
            <button
              type="button"
              onClick={() => onOpenCustomMetric(metric)}
              aria-label={`Log ${metric.name}`}
              className="flex h-full w-full flex-col justify-between p-5 text-left"
            >
              <div className="mt-4 flex flex-wrap items-baseline gap-x-1.5 pr-4">
                <span className="tabular-nums text-[40px] font-bold leading-none tracking-[-0.035em] text-white sm:text-[42px]">
                  {formatNumberCompact(metric.value)}
                </span>
                {metric.unit && (
                  <span className="text-[15px] font-medium text-[#8E8E93]">
                    {metric.unit}
                  </span>
                )}
              </div>

              <div className="mt-5">
                <div className="truncate text-[16px] font-semibold tracking-[-0.015em] text-white">
                  {metric.name}
                </div>
                <div className="mt-0.5 truncate text-[13px] text-[#8E8E93]">
                  {metric.updatedAt ? formatRelativeTime(metric.updatedAt, nowMs) : 'Tap to log'}
                </div>
              </div>
            </button>

            <button
              type="button"
              onClick={() => onOpenCustomMetric(metric)}
              aria-label={`Edit ${metric.name}`}
              title={`Edit ${metric.name}`}
              className="absolute right-3.5 top-3.5 z-10 flex h-8 w-8 items-center justify-center rounded-full text-[#636368] transition-colors hover:bg-white/[0.06] hover:text-white"
            >
              <SlidersHorizontal className="h-[17px] w-[17px]" strokeWidth={1.85} />
            </button>
          </div>
        ))}

        {/* Dark square "+" tile to add custom tracked counters */}
        <button
          type="button"
          onClick={onAddCustomMetric}
          aria-label="Add custom counter"
          title="Add custom counter"
          className="bento-add-tile order-9 flex min-h-[172px] flex-col items-center justify-center gap-2 text-[#45454C] hover:text-[#8E8E93] sm:min-h-[180px]"
        >
          <Plus className="h-14 w-14" strokeWidth={1.3} />
        </button>
      </div>
    </div>
  );
}
