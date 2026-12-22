const MONTH_SHORT = [
  'Jan',
  'Feb',
  'Mar',
  'Apr',
  'May',
  'Jun',
  'Jul',
  'Aug',
  'Sep',
  'Oct',
  'Nov',
  'Dec',
];

const WEEKDAY_SHORT = ['Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat', 'Sun'];

export function pad2(n: number): string {
  return String(n).padStart(2, '0');
}

/** Local timezone-safe YYYY-MM-DD key. */
export function toDateKey(input: Date | number = new Date()): string {
  const d = typeof input === 'number' ? new Date(input) : input;
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`;
}

/** Parses YYYY-MM-DD into a local Date anchored at 12:00 PM to prevent DST shifts. */
export function parseDateKey(dateKey: string): Date {
  const [y, m, d] = dateKey.split('-').map(Number);
  return new Date(y, (m || 1) - 1, d || 1, 12, 0, 0, 0);
}

export function addDaysToDateKey(dateKey: string, deltaDays: number): string {
  const d = parseDateKey(dateKey);
  d.setDate(d.getDate() + deltaDays);
  return toDateKey(d);
}

/** Returns Monday=0 ... Sunday=6 for a Date. */
export function getIsoWeekdayIndex(date: Date): number {
  return (date.getDay() + 6) % 7;
}

/** Monday YYYY-MM-DD key for the week containing the given date or epoch ms. */
export function getMondayWeekKey(input: Date | number | string = new Date()): string {
  const d =
    typeof input === 'string'
      ? parseDateKey(input)
      : typeof input === 'number'
        ? new Date(input)
        : new Date(input.getTime());
  const offset = getIsoWeekdayIndex(d);
  d.setHours(12, 0, 0, 0);
  d.setDate(d.getDate() - offset);
  return toDateKey(d);
}

export function getNextWeekKey(weekKey: string): string {
  return addDaysToDateKey(weekKey, 7);
}

export function getPrevWeekKey(weekKey: string): string {
  return addDaysToDateKey(weekKey, -7);
}

export function getFridayDateKey(weekKey: string): string {
  return addDaysToDateKey(weekKey, 4);
}

export function formatShortDate(dateKey: string): string {
  const d = parseDateKey(dateKey);
  return `${MONTH_SHORT[d.getMonth()]} ${d.getDate()}`;
}

export function formatMonthYear(year: number, monthIndex: number): string {
  const monthNames = [
    'January',
    'February',
    'March',
    'April',
    'May',
    'June',
    'July',
    'August',
    'September',
    'October',
    'November',
    'December',
  ];
  return `${monthNames[monthIndex]} ${year}`;
}

export function formatWeekLabel(weekKey: string): string {
  const start = parseDateKey(weekKey);
  const end = parseDateKey(addDaysToDateKey(weekKey, 6));
  const startStr = `${MONTH_SHORT[start.getMonth()]} ${start.getDate()}`;
  const endStr =
    start.getMonth() === end.getMonth()
      ? `${end.getDate()}`
      : `${MONTH_SHORT[end.getMonth()]} ${end.getDate()}`;
  return `${startStr} – ${endStr}`;
}

export function formatRelativeTime(
  timestampMs: number | null | undefined,
  nowMs: number = Date.now(),
): string {
  if (!timestampMs) return 'No shifts yet';
  const diffMs = Math.max(0, nowMs - timestampMs);
  const diffSec = Math.floor(diffMs / 1000);
  if (diffSec < 60) return 'Just now';
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `${diffMin} min ago`;
  const diffHrs = Math.floor(diffMin / 60);
  if (diffHrs < 24) return `${diffHrs}h ago`;
  const diffDays = Math.floor(diffHrs / 24);
  if (diffDays < 7) return `${diffDays}d ago`;

  const d = new Date(timestampMs);
  const now = new Date(nowMs);
  const base = `${MONTH_SHORT[d.getMonth()]} ${d.getDate()}`;
  return d.getFullYear() === now.getFullYear() ? base : `${base}, ${d.getFullYear()}`;
}

export function formatElapsedClock(ms: number): string {
  const totalSec = Math.max(0, Math.floor(ms / 1000));
  const hrs = Math.floor(totalSec / 3600);
  const mins = Math.floor((totalSec % 3600) / 60);
  const secs = totalSec % 60;
  return `${pad2(hrs)}:${pad2(mins)}:${pad2(secs)}`;
}

export function formatDurationShort(ms: number): string {
  const totalMin = Math.max(0, Math.round(ms / 60000));
  const hrs = Math.floor(totalMin / 60);
  const mins = totalMin % 60;
  if (hrs === 0) return `${mins}m`;
  if (mins === 0) return `${hrs}h`;
  return `${hrs}h ${mins}m`;
}

export function formatHoursNumber(ms: number): string {
  const hours = Math.max(0, ms / 3600000);
  if (hours >= 100) return Math.round(hours).toString();
  return hours.toFixed(1);
}

export function formatNumberCompact(value: number): string {
  if (!Number.isFinite(value)) return '0';
  if (Number.isInteger(value)) return value.toLocaleString('en-US');
  return value.toLocaleString('en-US', { maximumFractionDigits: 2 });
}

export interface HeatmapMonth {
  year: number;
  month: number;
  label: string;
  /** Row-major (Mon–Sun) entries placed via CSS grid-flow-col grid-rows-7. */
  cells: Array<{ dateKey: string | null; isFuture: boolean }>;
}

export function getRolling3Months(nowMs: number = Date.now()): HeatmapMonth[] {
  const now = new Date(nowMs);
  const todayKey = toDateKey(now);
  const months: HeatmapMonth[] = [];

  for (let offset = -2; offset <= 0; offset++) {
    const first = new Date(now.getFullYear(), now.getMonth() + offset, 1, 12, 0, 0, 0);
    const year = first.getFullYear();
    const month = first.getMonth();
    const daysInMonth = new Date(year, month + 1, 0).getDate();
    const leadingBlanks = getIsoWeekdayIndex(first);

    const cells: Array<{ dateKey: string | null; isFuture: boolean }> = [];
    for (let i = 0; i < leadingBlanks; i++) {
      cells.push({ dateKey: null, isFuture: false });
    }
    for (let day = 1; day <= daysInMonth; day++) {
      const key = `${year}-${pad2(month + 1)}-${pad2(day)}`;
      cells.push({ dateKey: key, isFuture: key > todayKey });
    }

    months.push({
      year,
      month,
      label: MONTH_SHORT[month],
      cells,
    });
  }

  return months;
}

export interface CalendarCell {
  dateKey: string;
  day: number;
  inCurrentMonth: boolean;
  isToday: boolean;
}

export function getMonthCalendarCells(
  year: number,
  monthIndex: number,
  todayKey: string = toDateKey(),
): CalendarCell[] {
  const first = new Date(year, monthIndex, 1, 12, 0, 0, 0);
  const leading = getIsoWeekdayIndex(first);
  const daysInMonth = new Date(year, monthIndex + 1, 0).getDate();
  const totalSlots = Math.ceil((leading + daysInMonth) / 7) * 7;

  const cells: CalendarCell[] = [];
  for (let i = 0; i < totalSlots; i++) {
    const d = new Date(year, monthIndex, 1 - leading + i, 12, 0, 0, 0);
    const key = toDateKey(d);
    cells.push({
      dateKey: key,
      day: d.getDate(),
      inCurrentMonth: d.getMonth() === monthIndex && d.getFullYear() === year,
      isToday: key === todayKey,
    });
  }
  return cells;
}

export function getFridayDueLabel(
  weekKey: string,
  shipped: boolean,
  shippedAt: number | null | undefined,
  nowMs: number = Date.now(),
): string {
  if (shipped) {
    return shippedAt ? `Shipped · ${formatShortDate(toDateKey(shippedAt))}` : 'Shipped';
  }
  const fridayKey = getFridayDateKey(weekKey);
  const todayKey = toDateKey(nowMs);
  if (todayKey === fridayKey) return 'Due today';
  if (todayKey > fridayKey) return `Past Friday · ${formatShortDate(fridayKey)}`;
  const diffDays = Math.round(
    (parseDateKey(fridayKey).getTime() - parseDateKey(todayKey).getTime()) / 86400000,
  );
  if (diffDays === 1) return 'Due tomorrow';
  return 'Due Friday';
}

export { MONTH_SHORT, WEEKDAY_SHORT };
