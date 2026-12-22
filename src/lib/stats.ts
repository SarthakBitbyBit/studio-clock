import { DEPARTMENTS } from '../constants';
import type {
  ActiveShift,
  DepartmentMeta,
  HoursCardRange,
  Shift,
  StudioSettings,
} from '../types';
import { addDaysToDateKey, getMondayWeekKey, toDateKey } from './date';

export type StatsRange = HoursCardRange | '30d';

export function getElapsedMs(shift: ActiveShift, nowMs: number = Date.now()): number {
  const end = shift.isPaused && shift.pausedAt ? shift.pausedAt : nowMs;
  return Math.max(0, end - shift.startedAt - shift.accumulatedPausedMs);
}

export function isDateKeyInRange(
  dateKey: string,
  range: StatsRange,
  nowMs: number = Date.now(),
): boolean {
  if (range === 'all') return true;
  const todayKey = toDateKey(nowMs);
  if (range === 'week') {
    const monday = getMondayWeekKey(todayKey);
    const sunday = addDaysToDateKey(monday, 6);
    return dateKey >= monday && dateKey <= sunday;
  }
  if (range === '7d') {
    return dateKey >= addDaysToDateKey(todayKey, -6) && dateKey <= todayKey;
  }
  return dateKey >= addDaysToDateKey(todayKey, -29) && dateKey <= todayKey;
}

export function filterShiftsByRange(
  shifts: Shift[],
  range: StatsRange,
  nowMs: number = Date.now(),
): Shift[] {
  return shifts.filter((s) => isDateKeyInRange(s.dateKey, range, nowMs));
}

export function sumDurationMs(shifts: Shift[]): number {
  return shifts.reduce((acc, s) => acc + Math.max(0, s.durationMs), 0);
}

export interface DaySummary {
  count: number;
  totalMs: number;
  shifts: Shift[];
}

export function buildDailyShiftMap(shifts: Shift[]): Record<string, DaySummary> {
  const map: Record<string, DaySummary> = {};
  for (const shift of shifts) {
    const bucket = map[shift.dateKey];
    if (!bucket) {
      map[shift.dateKey] = { count: 1, totalMs: shift.durationMs, shifts: [shift] };
    } else {
      bucket.count += 1;
      bucket.totalMs += shift.durationMs;
      bucket.shifts.push(shift);
    }
  }
  return map;
}

export interface DepartmentSplit {
  department: DepartmentMeta;
  totalMs: number;
  hours: number;
  shiftCount: number;
  actualPct: number;
  targetPct: number;
  deltaPct: number;
  targetHours: number;
  /** Progress ratio of logged hours vs department's share of weekly goal (0..1). */
  progressRatio: number;
}

export function computeDepartmentSplits(
  shifts: Shift[],
  settings: StudioSettings,
  goalHoursMultiplier: number = 1,
): DepartmentSplit[] {
  const totalMs = sumDurationMs(shifts);
  const effectiveGoalHours = Math.max(0.25, settings.weeklyGoalHours * goalHoursMultiplier);

  return DEPARTMENTS.map((dept) => {
    const deptShifts = shifts.filter((s) => s.departmentId === dept.id);
    const deptMs = sumDurationMs(deptShifts);
    const hours = deptMs / 3600000;
    const actualPct = totalMs > 0 ? (deptMs / totalMs) * 100 : 0;
    const targetPct = settings.departmentTargets[dept.id] ?? dept.defaultTargetPct;
    const targetHours = (effectiveGoalHours * targetPct) / 100;
    const progressRatio =
      targetHours > 0 ? Math.min(1, hours / targetHours) : hours > 0 ? 1 : 0;

    return {
      department: dept,
      totalMs: deptMs,
      hours,
      shiftCount: deptShifts.length,
      actualPct,
      targetPct,
      deltaPct: actualPct - targetPct,
      targetHours,
      progressRatio,
    };
  });
}

export interface OutcomeSummary {
  yes: number;
  partial: number;
  no: number;
  total: number;
  completionRate: number;
}

export function computeOutcomeSummary(shifts: Shift[]): OutcomeSummary {
  let yes = 0;
  let partial = 0;
  let no = 0;
  for (const s of shifts) {
    if (s.outcome === 'yes') yes += 1;
    else if (s.outcome === 'partial') partial += 1;
    else no += 1;
  }
  const total = shifts.length;
  const weighted = yes + partial * 0.5;
  return {
    yes,
    partial,
    no,
    total,
    completionRate: total > 0 ? (weighted / total) * 100 : 0,
  };
}

export function getLatestShiftTimestamp(shifts: Shift[]): number | null {
  if (shifts.length === 0) return null;
  let latest = 0;
  for (const s of shifts) {
    if (s.endedAt > latest) latest = s.endedAt;
  }
  return latest || null;
}

export function getHoursCardLabel(range: HoursCardRange): string {
  if (range === 'week') return 'Hours logged';
  if (range === '7d') return 'Hours (7d)';
  return 'All-time hours';
}
