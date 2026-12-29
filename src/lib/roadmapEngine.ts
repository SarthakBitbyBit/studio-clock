import { ROADMAP_BY_WEEK_KEY, ROADMAP_WEEKS } from '../data/roadmap';
import type {
  CapacityTier,
  DailyCheckIn,
  FinanceEntry,
  RoadmapTask,
  RoadmapWeek,
  RoadmapWeekProgress,
  StructuredReview,
  WeekLoadType,
  WeeklyReview,
} from '../types';
import { getIsoWeekdayIndex, getMondayWeekKey, toDateKey } from './date';

export const WEEKDAY_NAMES = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'] as const;

export interface CurrentRoadmapResolution {
  week: RoadmapWeek;
  status: 'preflight_early' | 'active' | 'after_end';
  todayOffset: number;
}

export function getCurrentRoadmapWeek(nowMs: number = Date.now()): CurrentRoadmapResolution {
  const weekKey = getMondayWeekKey(nowMs);
  const todayOffset = getIsoWeekdayIndex(new Date(nowMs));
  const exact = ROADMAP_BY_WEEK_KEY[weekKey];
  if (exact) {
    return { week: exact, status: 'active', todayOffset };
  }
  const firstWeek = ROADMAP_WEEKS[0];
  const lastWeek = ROADMAP_WEEKS[ROADMAP_WEEKS.length - 1];
  if (weekKey < firstWeek.weekKey) {
    return { week: firstWeek, status: 'preflight_early', todayOffset };
  }
  return { week: lastWeek, status: 'after_end', todayOffset };
}

export function getEffectiveLoad(
  week: RoadmapWeek,
  progress?: RoadmapWeekProgress,
): WeekLoadType {
  return progress?.loadOverride ?? week.load;
}

export function getDefaultTierForLoad(load: WeekLoadType): CapacityTier {
  if (load === 'exam') return 'low';
  if (load === 'vacation' || load === 'shoot' || load === 'performance') return 'stretch';
  return 'standard';
}

export function getActiveTier(
  week: RoadmapWeek,
  progress?: RoadmapWeekProgress,
): CapacityTier {
  if (progress?.selectedTier) return progress.selectedTier;
  return getDefaultTierForLoad(getEffectiveLoad(week, progress));
}

export function isTaskInTier(task: RoadmapTask, tier: CapacityTier): boolean {
  if (tier === 'low') return task.priority === 1;
  if (tier === 'standard') return task.priority <= 3;
  return true;
}

export interface QueuedTaskItem {
  task: RoadmapTask;
  bucket: 'backlog' | 'today' | 'upcoming';
  dayLabel: string;
}

export interface DailyTaskQueue {
  tier: CapacityTier;
  load: WeekLoadType;
  targetHours: number;
  activeQueue: QueuedTaskItem[];
  upcomingQueue: QueuedTaskItem[];
  completedTasks: RoadmapTask[];
  skippedTasks: RoadmapTask[];
  primaryTask: QueuedTaskItem | null;
  backlogCount: number;
  todayScheduledCount: number;
  totalTierTasks: number;
  progressPct: number;
}

export function getTodaysTaskQueue(
  week: RoadmapWeek,
  progress: RoadmapWeekProgress | undefined,
  nowMs: number = Date.now(),
): DailyTaskQueue {
  const load = getEffectiveLoad(week, progress);
  const tier = getActiveTier(week, progress);
  const todayOffset = getIsoWeekdayIndex(new Date(nowMs));

  const completedSet = new Set(progress?.completedTaskIds ?? []);
  const skippedSet = new Set(progress?.skippedTaskIds ?? []);

  let tierTasks = week.tasks.filter((task) => isTaskInTier(task, tier));
  if (tierTasks.length === 0 && week.tasks.length > 0) {
    tierTasks = [week.tasks[0]];
  }

  const completedTasks: RoadmapTask[] = [];
  const skippedTasks: RoadmapTask[] = [];
  const activeRaw: QueuedTaskItem[] = [];
  const upcomingRaw: QueuedTaskItem[] = [];

  for (const task of tierTasks) {
    if (completedSet.has(task.id)) {
      completedTasks.push(task);
      continue;
    }
    if (skippedSet.has(task.id)) {
      skippedTasks.push(task);
      continue;
    }
    const dayLabel = WEEKDAY_NAMES[task.dayOffset] ?? 'Week';
    if (task.dayOffset < todayOffset) {
      activeRaw.push({ task, bucket: 'backlog', dayLabel });
    } else if (task.dayOffset === todayOffset) {
      activeRaw.push({ task, bucket: 'today', dayLabel });
    } else {
      upcomingRaw.push({ task, bucket: 'upcoming', dayLabel });
    }
  }

  // Hybrid Priority-Day Ordering:
  // 1. Strictly highest priority first (P1 -> P2 -> P3 -> P4)
  // 2. Older backlog days before today on priority ties
  activeRaw.sort((a, b) => {
    if (a.task.priority !== b.task.priority) {
      return a.task.priority - b.task.priority;
    }
    return a.task.dayOffset - b.task.dayOffset;
  });

  // Upcoming tasks sorted chronologically first, then by priority
  upcomingRaw.sort((a, b) => {
    if (a.task.dayOffset !== b.task.dayOffset) {
      return a.task.dayOffset - b.task.dayOffset;
    }
    return a.task.priority - b.task.priority;
  });

  const backlogCount = activeRaw.filter((i) => i.bucket === 'backlog').length;
  const todayScheduledCount = activeRaw.filter((i) => i.bucket === 'today').length;
  const primaryTask = activeRaw[0] ?? upcomingRaw[0] ?? null;

  const totalTierTasks = tierTasks.length;
  const resolvedCount = completedTasks.length + skippedTasks.length;
  const progressPct =
    totalTierTasks > 0 ? Math.min(100, Math.round((resolvedCount / totalTierTasks) * 100)) : 0;

  return {
    tier,
    load,
    targetHours: week.hours[tier],
    activeQueue: activeRaw,
    upcomingQueue: upcomingRaw,
    completedTasks,
    skippedTasks,
    primaryTask,
    backlogCount,
    todayScheduledCount,
    totalTierTasks,
    progressPct,
  };
}

export interface DueReviewsStatus {
  dateKey: string;
  monthKey: string;
  dailyCompleted: boolean;
  weeklyRequired: boolean;
  weeklyCompleted: boolean;
  monthlyRequired: boolean;
  monthlyCompleted: boolean;
  quarterlyRequired: boolean;
  quarterlyCompleted: boolean;
  gateRequired: boolean;
  gateCompleted: boolean;
  pendingCount: number;
}

export function getMonthKeyFromWeek(week: RoadmapWeek): string {
  // Use the week's end date (Sunday) YYYY-MM so month-end weeks align cleanly
  return week.endDate.slice(0, 7);
}

export function getDueReviews(
  week: RoadmapWeek,
  progress: RoadmapWeekProgress | undefined,
  dailyCheckIns: Record<string, DailyCheckIn>,
  weeklyReviews: WeeklyReview[],
  structuredReviews: StructuredReview[],
  nowMs: number = Date.now(),
): DueReviewsStatus {
  const dateKey = toDateKey(nowMs);
  const monthKey = getMonthKeyFromWeek(week);
  const todayOffset = getIsoWeekdayIndex(new Date(nowMs));

  const dailyCompleted = Boolean(dailyCheckIns[dateKey]);
  const weeklyCompleted = weeklyReviews.some((r) => r.weekKey === week.weekKey);
  const weeklyRequired = todayOffset === 6 || !weeklyCompleted;

  const monthlyRequired = week.reviewTriggers.includes('monthly');
  const monthlyCompleted = structuredReviews.some(
    (r) => r.kind === 'monthly' && r.periodKey === monthKey,
  );

  const quarterlyRequired = week.reviewTriggers.includes('quarterly');
  const quarterlyCompleted = structuredReviews.some(
    (r) => r.kind === 'quarterly' && r.periodKey === week.quarter,
  );

  const gateRequired = Boolean(week.gate);
  const gateCompleted = Boolean(progress?.gateOutcome);

  let pendingCount = 0;
  if (!dailyCompleted) pendingCount += 1;
  if (todayOffset === 6 && !weeklyCompleted) pendingCount += 1;
  if (monthlyRequired && !monthlyCompleted) pendingCount += 1;
  if (quarterlyRequired && !quarterlyCompleted) pendingCount += 1;
  if (gateRequired && !gateCompleted) pendingCount += 1;

  return {
    dateKey,
    monthKey,
    dailyCompleted,
    weeklyRequired,
    weeklyCompleted,
    monthlyRequired,
    monthlyCompleted,
    quarterlyRequired,
    quarterlyCompleted,
    gateRequired,
    gateCompleted,
    pendingCount,
  };
}

export function summarizeMonthFinance(
  entries: FinanceEntry[],
  monthKey: string,
): { expenseInr: number; incomeInr: number } {
  let expenseInr = 0;
  let incomeInr = 0;
  for (const e of entries) {
    if (!e.dateKey.startsWith(monthKey)) continue;
    if (e.type === 'expense') expenseInr += Math.max(0, e.amountInr);
    else incomeInr += Math.max(0, e.amountInr);
  }
  return { expenseInr, incomeInr };
}
