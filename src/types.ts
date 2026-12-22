export type DepartmentId =
  | 'writers_room'
  | 'directors_chair'
  | 'actors_gym'
  | 'production_hustle';

export type ShiftOutcome = 'yes' | 'partial' | 'no';

export type TabId = 'dashboard' | 'calendar' | 'stats' | 'review';

export type HoursCardRange = 'week' | '7d' | 'all';

export type SyncStatus = 'synced' | 'syncing' | 'offline' | 'local';

export interface DepartmentMeta {
  id: DepartmentId;
  name: string;
  shortName: string;
  defaultTargetPct: number;
  description: string;
}

export interface Shift {
  id: string;
  departmentId: DepartmentId;
  objective: string;
  startedAt: number;
  endedAt: number;
  durationMs: number;
  /** Local YYYY-MM-DD date key derived from endedAt (or startedAt when manually logged). */
  dateKey: string;
  outcome: ShiftOutcome;
  wrapNote: string;
  outputMetricId?: string | null;
  outputValue?: number | null;
  createdAt: number;
  updatedAt: number;
}

export interface ActiveShift {
  id: string;
  departmentId: DepartmentId;
  objective: string;
  startedAt: number;
  accumulatedPausedMs: number;
  pausedAt: number | null;
  isPaused: boolean;
  updatedAt: number;
}

export interface WeeklyLock {
  /** Monday local YYYY-MM-DD key identifying the week. */
  weekKey: string;
  title: string;
  note?: string;
  shipped: boolean;
  shippedAt?: number | null;
  updatedAt: number;
}

export interface WeeklyReview {
  id: string;
  /** Monday local YYYY-MM-DD key identifying the week. */
  weekKey: string;
  shipped: string;
  stalled: string;
  nextFridayLock: string;
  createdAt: number;
  updatedAt: number;
}

export interface CustomMetric {
  id: string;
  name: string;
  unit: string;
  departmentId?: DepartmentId | null;
  value: number;
  createdAt: number;
  updatedAt: number;
}

export type DepartmentTargets = Record<DepartmentId, number>;

export interface StudioSettings {
  weeklyGoalHours: number;
  departmentTargets: DepartmentTargets;
  hoursCardRange?: HoursCardRange;
  updatedAt: number;
}

export interface StudioDataSnapshot {
  shifts: Shift[];
  weeklyLocks: Record<string, WeeklyLock>;
  reviews: WeeklyReview[];
  customMetrics: CustomMetric[];
  activeShift: ActiveShift | null;
  settings: StudioSettings;
}

export interface StudioBackupPayload extends StudioDataSnapshot {
  app: 'studio-clock';
  schemaVersion: 1;
  exportedAt: number;
}
