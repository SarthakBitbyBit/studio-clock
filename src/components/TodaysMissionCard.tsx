import { useState } from 'react';
import {
  AlertTriangle,
  ArrowRight,
  Check,
  ChevronDown,
  ChevronUp,
  Clock,
  ExternalLink,
  Play,
  SkipForward,
} from 'lucide-react';
import { DEPARTMENT_MAP, MONTHLY_BUDGET_CAP_INR } from '../constants';
import type {
  CapacityTier,
  DepartmentId,
  RoadmapWeek,
  RoadmapWeekProgress,
} from '../types';
import type { DailyTaskQueue, DueReviewsStatus } from '../lib/roadmapEngine';

interface TodaysMissionCardProps {
  week: RoadmapWeek;
  status: 'preflight_early' | 'active' | 'after_end';
  progress: RoadmapWeekProgress | undefined;
  queue: DailyTaskQueue;
  dueReviews: DueReviewsStatus;
  monthExpenseInr: number;
  hasActiveShift: boolean;
  onStartTaskShift: (
    deptId: DepartmentId,
    objective: string,
    roadmapTaskId: string,
  ) => Promise<void> | void;
  onToggleTask: (weekKey: string, taskId: string, forceDone?: boolean) => Promise<void> | void;
  onSkipTask: (weekKey: string, taskId: string) => Promise<void> | void;
  onSelectTier: (weekKey: string, tier: CapacityTier) => Promise<void> | void;
  onCollapseFallback: (weekKey: string) => Promise<void> | void;
  onOpenReview: () => void;
  onOpenRoadmap: () => void;
  onOpenFinance: () => void;
}

const TIER_LABELS: Array<{ id: CapacityTier; label: string }> = [
  { id: 'low', label: 'Low' },
  { id: 'standard', label: 'Std' },
  { id: 'stretch', label: 'Stretch' },
];

const LOAD_BADGES: Record<string, string> = {
  preflight: 'Preflight',
  term: 'Term',
  exam: 'Exam Mode',
  recovery: 'Recovery',
  shoot: 'Shoot Block',
  vacation: 'Vacation',
  performance: 'Show Week',
};

export function TodaysMissionCard({
  week,
  status,
  progress,
  queue,
  dueReviews,
  monthExpenseInr,
  hasActiveShift,
  onStartTaskShift,
  onToggleTask,
  onSkipTask,
  onSelectTier,
  onCollapseFallback,
  onOpenReview,
  onOpenRoadmap,
  onOpenFinance,
}: TodaysMissionCardProps) {
  const [expanded, setExpanded] = useState(false);
  const [starting, setStarting] = useState(false);

  const primary = queue.primaryTask;
  const primaryDept = primary ? DEPARTMENT_MAP[primary.task.departmentId] : null;
  const overBudget = monthExpenseInr > MONTHLY_BUDGET_CAP_INR;

  const handleStartPrimary = async () => {
    if (!primary || starting) return;
    setStarting(true);
    try {
      await onStartTaskShift(
        primary.task.departmentId,
        `[${primary.task.projectTag}] ${primary.task.title}`,
        primary.task.id,
      );
    } finally {
      setStarting(false);
    }
  };

  return (
    <section
      aria-label="Today's Assigned Tasks"
      className="bento-card col-span-2 p-5 sm:p-6 lg:col-span-4"
    >
      {/* Top Status Strip */}
      <div className="flex flex-wrap items-center justify-between gap-2.5">
        <div className="flex flex-wrap items-center gap-2">
          <button
            type="button"
            onClick={onOpenRoadmap}
            className="inline-flex items-center gap-1.5 rounded-full border border-white/[0.1] bg-[#16161A] px-3 py-1 text-[11.5px] font-semibold text-white transition-colors hover:border-white/25"
          >
            <span>{week.weekNumber === 0 ? 'Preflight' : `W${String(week.weekNumber).padStart(2, '0')}`}</span>
            <span className="text-[#6E6E73]">·</span>
            <span className="text-[#AEAEB2]">{week.quarter}</span>
            <span className="text-[#6E6E73]">·</span>
            <span className="text-[#D1D1D6]">{LOAD_BADGES[queue.load] ?? queue.load}</span>
          </button>

          {status === 'preflight_early' && (
            <span className="rounded-full border border-white/[0.08] bg-white/[0.05] px-2.5 py-0.5 text-[11px] font-medium text-[#D1D1D6]">
              Starts 30 Dec (ready early)
            </span>
          )}

          {week.gate && !progress?.gateOutcome && (
            <button
              type="button"
              onClick={onOpenReview}
              className="inline-flex items-center gap-1 rounded-full border border-white/25 bg-white text-[11px] font-bold text-[#060608] px-2.5 py-0.5 transition-opacity hover:opacity-90"
            >
              <AlertTriangle className="h-3 w-3" />
              {week.gate.title}
            </button>
          )}

          {dueReviews.pendingCount > 0 && (
            <button
              type="button"
              onClick={onOpenReview}
              className="inline-flex items-center gap-1 rounded-full border border-white/[0.12] bg-[#202026] px-2.5 py-0.5 text-[11px] font-medium text-white transition-colors hover:border-white/25"
            >
              {dueReviews.pendingCount} review{dueReviews.pendingCount === 1 ? '' : 's'} due
              <ArrowRight className="h-3 w-3" />
            </button>
          )}

          <button
            type="button"
            onClick={onOpenFinance}
            className={`tabular-nums rounded-full border px-2.5 py-0.5 text-[11px] font-medium transition-colors ${
              overBudget
                ? 'border-white/40 bg-white/[0.12] text-white'
                : 'border-white/[0.07] bg-[#141418] text-[#8E8E93] hover:text-white'
            }`}
          >
            ₹{monthExpenseInr.toLocaleString('en-IN')} / ₹{MONTHLY_BUDGET_CAP_INR.toLocaleString('en-IN')} mo
          </button>
        </div>

        {/* Tier Selector */}
        <div
          className="inline-flex items-center rounded-full border border-white/[0.08] bg-[#101014] p-0.5"
          role="group"
          aria-label="Weekly capacity tier"
        >
          {TIER_LABELS.map((t) => {
            const active = queue.tier === t.id;
            return (
              <button
                key={t.id}
                type="button"
                onClick={() => void onSelectTier(week.weekKey, t.id)}
                className={[
                  'rounded-full px-2.5 py-1 text-[11px] font-semibold transition-colors',
                  active ? 'bg-white text-[#060608]' : 'text-[#8E8E93] hover:text-white',
                ].join(' ')}
              >
                {t.label} ({week.hours[t.id]}h)
              </button>
            );
          })}
        </div>
      </div>

      {/* Week Objective + Protected Context */}
      <div className="mt-4 flex flex-wrap items-baseline justify-between gap-2">
        <div className="min-w-0 flex-1">
          <div className="text-[11px] font-semibold uppercase tracking-[0.08em] text-[#8E8E93]">
            Today&apos;s Mission · {queue.completedTasks.length}/{queue.totalTierTasks} done this week
          </div>
          <p className="mt-1 text-[13.5px] text-[#AEAEB2]">{week.objective}</p>
        </div>
        {queue.backlogCount > 0 && (
          <span className="tabular-nums rounded-full border border-white/[0.1] bg-white/[0.05] px-2.5 py-0.5 text-[11px] font-medium text-[#D1D1D6]">
            {queue.backlogCount} backlog in priority order
          </span>
        )}
      </div>

      {/* Primary Assigned Task Spotlight */}
      {primary ? (
        <div className="mt-4 rounded-[20px] border border-white/[0.1] bg-[#111115] p-4 sm:p-5">
          <div className="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
            <div className="min-w-0 flex-1">
              <div className="flex flex-wrap items-center gap-1.5">
                <span className="rounded-md bg-white px-1.5 py-0.5 text-[10.5px] font-bold text-[#060608]">
                  P{primary.task.priority}
                </span>
                <span className="rounded-md border border-white/[0.1] bg-[#1B1B20] px-2 py-0.5 text-[10.5px] font-semibold uppercase tracking-wider text-white">
                  {primary.bucket === 'backlog'
                    ? `Backlog · ${primary.dayLabel}`
                    : primary.bucket === 'today'
                      ? `Today · ${primary.dayLabel}`
                      : `Up Next · ${primary.dayLabel}`}
                </span>
                <span className="rounded-md border border-white/[0.08] px-2 py-0.5 text-[10.5px] font-medium text-[#AEAEB2]">
                  [{primary.task.projectTag}]
                </span>
                {primaryDept && (
                  <span className="text-[11.5px] text-[#8E8E93]">{primaryDept.name}</span>
                )}
                <span className="inline-flex items-center gap-1 text-[11.5px] text-[#8E8E93]">
                  <Clock className="h-3 w-3" />
                  {primary.task.estimatedMinutes}m
                </span>
              </div>

              <h2 className="mt-2 text-[17px] font-bold leading-snug tracking-tight text-white sm:text-[18px]">
                {primary.task.title}
              </h2>

              {primary.task.doneWhen && (
                <p className="mt-1 text-[12.5px] text-[#8E8E93]">
                  Done when: <span className="text-[#C7C7CC]">{primary.task.doneWhen}</span>
                </p>
              )}

              {primary.task.resourceUrl && (
                <a
                  href={primary.task.resourceUrl}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="mt-2 inline-flex items-center gap-1 text-[12px] font-medium text-white underline decoration-white/30 underline-offset-4 hover:decoration-white"
                >
                  Open resource
                  <ExternalLink className="h-3 w-3" />
                </a>
              )}
            </div>

            <div className="flex shrink-0 flex-wrap items-center gap-2">
              <button
                type="button"
                disabled={starting || hasActiveShift}
                onClick={() => void handleStartPrimary()}
                title={hasActiveShift ? 'Finish or pause active shift first' : 'Clock in to this task'}
                className="oled-btn-primary px-4 py-2.5 text-[13.5px]"
              >
                <Play className="h-3.5 w-3.5 fill-current" />
                {hasActiveShift ? 'Shift Running' : starting ? 'Starting…' : 'Start Shift'}
              </button>

              <button
                type="button"
                onClick={() => void onToggleTask(week.weekKey, primary.task.id, true)}
                aria-label="Mark primary task done"
                title="Mark done without timer"
                className="oled-btn-secondary px-3 py-2.5 text-[12.5px]"
              >
                <Check className="h-3.5 w-3.5" />
                Done
              </button>

              <button
                type="button"
                onClick={() => void onSkipTask(week.weekKey, primary.task.id)}
                aria-label="Skip task for this week"
                title="Defer / skip"
                className="flex h-10 w-10 items-center justify-center rounded-full border border-white/[0.08] bg-[#18181C] text-[#8E8E93] transition-colors hover:text-white"
              >
                <SkipForward className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>
        </div>
      ) : (
        <div className="mt-4 rounded-[20px] border border-white/[0.08] bg-[#111115] p-5 text-center">
          <p className="text-[15px] font-semibold text-white">
            All {queue.tier} tasks for this week are cleared.
          </p>
          <p className="mt-1 text-[12.5px] text-[#8E8E93]">
            Deliverable: {week.deliverable}. Log your review or protect your rest.
          </p>
          <div className="mt-3 flex justify-center gap-2">
            <button type="button" onClick={onOpenReview} className="oled-btn-primary text-[12.5px]">
              Open Review
            </button>
          </div>
        </div>
      )}

      {/* Queue Footer Controls */}
      <div className="mt-3.5 flex flex-wrap items-center justify-between gap-2 text-[12px]">
        <button
          type="button"
          onClick={() => setExpanded((e) => !e)}
          className="inline-flex items-center gap-1.5 font-medium text-[#AEAEB2] transition-colors hover:text-white"
        >
          {expanded ? <ChevronUp className="h-3.5 w-3.5" /> : <ChevronDown className="h-3.5 w-3.5" />}
          <span>
            {expanded ? 'Hide' : 'Show'} full week queue (
            {queue.activeQueue.length + queue.upcomingQueue.length} remaining)
          </span>
        </button>

        <div className="flex items-center gap-3">
          {queue.tier !== 'low' && (
            <button
              type="button"
              onClick={() => void onCollapseFallback(week.weekKey)}
              className="text-[#8E8E93] underline decoration-white/20 underline-offset-4 transition-colors hover:text-white"
              title={week.fallback}
            >
              Week collapsing? Switch to fallback
            </button>
          )}
          <span className="hidden text-[#6E6E73] sm:inline">
            College 9am–4:30pm · CSE 2h · 9–11pm protected
          </span>
        </div>
      </div>

      {/* Expandable Full Priority-Ordered Week Queue */}
      {expanded && (
        <div className="mt-3.5 space-y-2 border-t border-white/[0.06] pt-3.5">
          {[...queue.activeQueue, ...queue.upcomingQueue].map((item) => {
            const dept = DEPARTMENT_MAP[item.task.departmentId];
            return (
              <div
                key={item.task.id}
                className="flex flex-wrap items-center justify-between gap-2 rounded-2xl border border-white/[0.06] bg-[#101014] px-3.5 py-2.5"
              >
                <div className="flex min-w-0 flex-1 items-start gap-2.5">
                  <button
                    type="button"
                    onClick={() => void onToggleTask(week.weekKey, item.task.id, true)}
                    aria-label={`Mark ${item.task.title} complete`}
                    className="mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded-full border border-white/25 text-transparent transition-colors hover:border-white hover:text-white"
                  >
                    <Check className="h-3 w-3" />
                  </button>
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
                      <span className="rounded bg-white/[0.12] px-1.5 py-0.2 font-semibold text-white">
                        P{item.task.priority}
                      </span>
                      <span className="text-[#8E8E93]">
                        {item.bucket === 'backlog'
                          ? `Backlog (${item.dayLabel})`
                          : item.bucket === 'today'
                            ? `Today (${item.dayLabel})`
                            : item.dayLabel}
                      </span>
                      <span className="text-[#6E6E73]">·</span>
                      <span className="text-[#AEAEB2]">[{item.task.projectTag}]</span>
                      <span className="text-[#6E6E73]">·</span>
                      <span className="text-[#8E8E93]">
                        {dept.shortName} · {item.task.estimatedMinutes}m
                      </span>
                    </div>
                    <p className="mt-0.5 text-[13.5px] font-medium text-white">
                      {item.task.title}
                    </p>
                  </div>
                </div>

                <button
                  type="button"
                  disabled={hasActiveShift}
                  onClick={() =>
                    void onStartTaskShift(
                      item.task.departmentId,
                      `[${item.task.projectTag}] ${item.task.title}`,
                      item.task.id,
                    )
                  }
                  className="oled-btn-secondary px-3 py-1.5 text-[12px]"
                >
                  <Play className="h-3 w-3 fill-current" />
                  Start
                </button>
              </div>
            );
          })}

          {queue.completedTasks.length > 0 && (
            <div className="pt-1">
              <div className="mb-1.5 text-[11px] font-medium uppercase tracking-wider text-[#6E6E73]">
                Completed this week ({queue.completedTasks.length})
              </div>
              <div className="space-y-1.5">
                {queue.completedTasks.map((task) => (
                  <div
                    key={task.id}
                    className="flex items-center justify-between gap-2 rounded-xl border border-white/[0.04] bg-[#0B0B0D] px-3 py-2 text-[12.5px] text-[#6E6E73]"
                  >
                    <div className="flex items-center gap-2 truncate">
                      <Check className="h-3.5 w-3.5 shrink-0 text-white" />
                      <span className="truncate line-through">{task.title}</span>
                    </div>
                    <button
                      type="button"
                      onClick={() => void onToggleTask(week.weekKey, task.id, false)}
                      className="shrink-0 text-[11px] text-[#6E6E73] hover:text-white"
                    >
                      Undo
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}

          <div className="rounded-xl border border-white/[0.05] bg-[#0D0D10] px-3.5 py-2.5 text-[12px] text-[#8E8E93]">
            <span className="font-semibold text-[#D1D1D6]">Collapse Fallback:</span> {week.fallback}
          </div>
        </div>
      )}
    </section>
  );
}
