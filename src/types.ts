export type DepartmentId =
  | 'writers_room'
  | 'directors_chair'
  | 'actors_gym'
  | 'production_hustle';

export type ShiftOutcome = 'yes' | 'partial' | 'no';

export type TabId = 'dashboard' | 'roadmap' | 'review' | 'hub' | 'calendar' | 'stats';

export type HoursCardRange = 'week' | '7d' | 'all';

export type SyncStatus = 'synced' | 'syncing' | 'offline' | 'local';

export type CapacityTier = 'low' | 'standard' | 'stretch';

export type TaskPriority = 1 | 2 | 3 | 4;

export type WeekLoadType =
  | 'preflight'
  | 'term'
  | 'exam'
  | 'recovery'
  | 'shoot'
  | 'vacation'
  | 'performance';

export type ProjectTag =
  | 'IFP'
  | 'RASM'
  | 'FYEO'
  | 'PORTFOLIO'
  | 'FEATURE'
  | 'OTT'
  | 'CRAFT'
  | 'ADMIN';

export type RoadmapTaskKind = 'core' | 'learn' | 'assignment' | 'networking' | 'gate';

export type ReviewTriggerKind = 'weekly' | 'monthly' | 'quarterly' | 'gate';

export interface DepartmentMeta {
  id: DepartmentId;
  name: string;
  shortName: string;
  defaultTargetPct: number;
  description: string;
}

export interface RoadmapTask {
  id: string;
  title: string;
  /** 1 = Critical/Dated/Gate, 2 = Core Make, 3 = Learn/Drill, 4 = Stretch/Networking */
  priority: TaskPriority;
  /** Target weekday inside the week: 0 = Mon ... 6 = Sun */
  dayOffset: number;
  kind: RoadmapTaskKind;
  departmentId: DepartmentId;
  projectTag: ProjectTag;
  estimatedMinutes: number;
  resourceUrl?: string;
  doneWhen?: string;
}

export interface RoadmapGate {
  id: string;
  title: string;
  date: string;
  passCriteria: string;
  failAction: string;
}

export interface RoadmapWeek {
  weekNumber: number;
  weekKey: string;
  startDate: string;
  endDate: string;
  quarter: string;
  quarterMilestone: string;
  load: WeekLoadType;
  objective: string;
  tasks: RoadmapTask[];
  deliverable: string;
  doneWhen: string;
  fallback: string;
  hours: {
    low: number;
    standard: number;
    stretch: number;
  };
  gate?: RoadmapGate;
  networkingTarget?: string;
  reflectionPrompt: string;
  reviewTriggers: ReviewTriggerKind[];
}

export interface RoadmapWeekProgress {
  weekKey: string;
  selectedTier: CapacityTier;
  loadOverride?: WeekLoadType | null;
  completedTaskIds: string[];
  skippedTaskIds: string[];
  collapsedToFallback?: boolean;
  spendInr: number;
  blocker: string;
  evidencePath: string;
  gateOutcome?: 'passed' | 'failed' | 'deferred' | null;
  updatedAt: number;
}

export interface DailyCheckIn {
  dateKey: string;
  topTarget: string;
  completed: boolean;
  reflectionNote: string;
  energy: 'good' | 'tight' | 'drained';
  updatedAt: number;
}

export interface StructuredReview {
  id: string;
  kind: 'monthly' | 'quarterly' | 'gate';
  periodKey: string;
  title: string;
  answers: Record<string, string>;
  spendInr?: number | null;
  outcome?: string;
  createdAt: number;
  updatedAt: number;
}

export interface NetworkContact {
  id: string;
  name: string;
  role: string;
  howKnown: string;
  lastContactDate: string;
  whatSent: string;
  replyStatus: 'waiting' | 'replied' | 'meeting' | 'archived';
  nextFollowUpDate: string;
  notes: string;
  createdAt: number;
  updatedAt: number;
}

export interface FinanceEntry {
  id: string;
  dateKey: string;
  projectTag: ProjectTag;
  description: string;
  amountInr: number;
  type: 'expense' | 'income';
  createdAt: number;
  updatedAt: number;
}

export type OpportunityStage = 'watching' | 'prepping' | 'submitted' | 'selected' | 'skipped';

export interface OpportunityRecord {
  id: string;
  status: OpportunityStage;
  notes: string;
  updatedAt: number;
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
  roadmapTaskId?: string | null;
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
  roadmapTaskId?: string | null;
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
  roadmapProgress: Record<string, RoadmapWeekProgress>;
  dailyCheckIns: Record<string, DailyCheckIn>;
  structuredReviews: StructuredReview[];
  networkContacts: NetworkContact[];
  financeEntries: FinanceEntry[];
  opportunityRecords: Record<string, OpportunityRecord>;
  completedResourceIds: string[];
}

export interface StudioBackupPayload extends StudioDataSnapshot {
  app: 'studio-clock';
  schemaVersion: 1 | 2;
  exportedAt: number;
}
