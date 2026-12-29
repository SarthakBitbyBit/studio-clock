import { createDefaultSettings, DEPARTMENT_IDS, SCHEMA_VERSION, STORAGE_KEYS } from '../constants';
import type {
  ActiveShift,
  CapacityTier,
  CustomMetric,
  DailyCheckIn,
  DepartmentId,
  FinanceEntry,
  NetworkContact,
  OpportunityRecord,
  OpportunityStage,
  ProjectTag,
  RoadmapWeekProgress,
  Shift,
  ShiftOutcome,
  StructuredReview,
  StudioBackupPayload,
  StudioDataSnapshot,
  StudioSettings,
  WeekLoadType,
  WeeklyLock,
  WeeklyReview,
} from '../types';

export function createEmptySnapshot(): StudioDataSnapshot {
  return {
    shifts: [],
    weeklyLocks: {},
    reviews: [],
    customMetrics: [],
    activeShift: null,
    settings: createDefaultSettings(),
    roadmapProgress: {},
    dailyCheckIns: {},
    structuredReviews: [],
    networkContacts: [],
    financeEntries: [],
    opportunityRecords: {},
    completedResourceIds: [],
  };
}

export function generateId(prefix = 'id'): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return `${prefix}_${crypto.randomUUID().slice(0, 12)}`;
  }
  return `${prefix}_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 8)}`;
}

function safeGetItem(key: string): string | null {
  try {
    return window.localStorage.getItem(key);
  } catch {
    return null;
  }
}

function safeSetItem(key: string, value: string): void {
  try {
    window.localStorage.setItem(key, value);
  } catch {
    // Ignore storage quota or private browsing errors
  }
}

function safeRemoveItem(key: string): void {
  try {
    window.localStorage.removeItem(key);
  } catch {
    // Ignore
  }
}

export function loadActiveShiftLocal(): ActiveShift | null {
  const raw = safeGetItem(STORAGE_KEYS.activeShift);
  if (!raw) return null;
  try {
    const parsed: unknown = JSON.parse(raw);
    return sanitizeActiveShift(parsed);
  } catch {
    return null;
  }
}

export function saveActiveShiftLocal(shift: ActiveShift | null): void {
  if (!shift) {
    safeRemoveItem(STORAGE_KEYS.activeShift);
    return;
  }
  safeSetItem(STORAGE_KEYS.activeShift, JSON.stringify(shift));
}

export function loadLocalModeChosen(): boolean {
  return safeGetItem(STORAGE_KEYS.localModeChosen) === '1';
}

export function saveLocalModeChosen(chosen: boolean): void {
  if (chosen) safeSetItem(STORAGE_KEYS.localModeChosen, '1');
  else safeRemoveItem(STORAGE_KEYS.localModeChosen);
}

export function loadLocalSnapshot(): StudioDataSnapshot {
  const raw = safeGetItem(STORAGE_KEYS.localSnapshot);
  if (!raw) {
    return {
      ...createEmptySnapshot(),
      activeShift: loadActiveShiftLocal(),
    };
  }
  try {
    const parsed: unknown = JSON.parse(raw);
    const snapshot = sanitizeSnapshot(parsed);
    const mirroredActive = loadActiveShiftLocal();
    if (
      mirroredActive &&
      (!snapshot.activeShift || mirroredActive.updatedAt >= snapshot.activeShift.updatedAt)
    ) {
      snapshot.activeShift = mirroredActive;
    }
    return snapshot;
  } catch {
    return {
      ...createEmptySnapshot(),
      activeShift: loadActiveShiftLocal(),
    };
  }
}

export function saveLocalSnapshot(snapshot: StudioDataSnapshot): void {
  safeSetItem(STORAGE_KEYS.localSnapshot, JSON.stringify(snapshot));
  saveActiveShiftLocal(snapshot.activeShift);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

function isDepartmentId(value: unknown): value is DepartmentId {
  return typeof value === 'string' && DEPARTMENT_IDS.includes(value as DepartmentId);
}

function isOutcome(value: unknown): value is ShiftOutcome {
  return value === 'yes' || value === 'partial' || value === 'no';
}

function isDateKey(value: unknown): value is string {
  return typeof value === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(value);
}

function asFiniteNumber(value: unknown, fallback = 0): number {
  return typeof value === 'number' && Number.isFinite(value) ? value : fallback;
}

const VALID_TIERS: CapacityTier[] = ['low', 'standard', 'stretch'];
const VALID_LOADS: WeekLoadType[] = [
  'preflight',
  'term',
  'exam',
  'recovery',
  'shoot',
  'vacation',
  'performance',
];
const VALID_TAGS: ProjectTag[] = [
  'IFP',
  'RASM',
  'FYEO',
  'PORTFOLIO',
  'FEATURE',
  'OTT',
  'CRAFT',
  'ADMIN',
];
const VALID_OPP_STAGES: OpportunityStage[] = [
  'watching',
  'prepping',
  'submitted',
  'selected',
  'skipped',
];

function isProjectTag(value: unknown): value is ProjectTag {
  return typeof value === 'string' && VALID_TAGS.includes(value as ProjectTag);
}

function sanitizeStringArray(raw: unknown, maxItems = 100, maxLen = 64): string[] {
  if (!Array.isArray(raw)) return [];
  const out: string[] = [];
  for (const item of raw) {
    if (typeof item === 'string' && item.trim() && out.length < maxItems) {
      out.push(item.trim().slice(0, maxLen));
    }
  }
  return Array.from(new Set(out));
}

export function sanitizeShift(raw: unknown): Shift | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  if (!isDepartmentId(raw.departmentId)) return null;
  if (typeof raw.objective !== 'string') return null;
  if (!isDateKey(raw.dateKey)) return null;

  const startedAt = asFiniteNumber(raw.startedAt);
  const endedAt = asFiniteNumber(raw.endedAt, startedAt);
  const durationMs = Math.max(0, asFiniteNumber(raw.durationMs, endedAt - startedAt));
  const now = Date.now();

  return {
    id: raw.id,
    departmentId: raw.departmentId,
    objective: raw.objective.trim().slice(0, 240),
    startedAt,
    endedAt,
    durationMs,
    dateKey: raw.dateKey,
    outcome: isOutcome(raw.outcome) ? raw.outcome : 'yes',
    wrapNote: typeof raw.wrapNote === 'string' ? raw.wrapNote.slice(0, 500) : '',
    outputMetricId:
      typeof raw.outputMetricId === 'string' && raw.outputMetricId ? raw.outputMetricId : null,
    outputValue:
      typeof raw.outputValue === 'number' && Number.isFinite(raw.outputValue)
        ? raw.outputValue
        : null,
    roadmapTaskId:
      typeof raw.roadmapTaskId === 'string' && raw.roadmapTaskId
        ? raw.roadmapTaskId.slice(0, 64)
        : null,
    createdAt: asFiniteNumber(raw.createdAt, now),
    updatedAt: asFiniteNumber(raw.updatedAt, now),
  };
}

export function sanitizeActiveShift(raw: unknown): ActiveShift | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  if (!isDepartmentId(raw.departmentId)) return null;
  if (typeof raw.objective !== 'string') return null;
  if (typeof raw.startedAt !== 'number' || !Number.isFinite(raw.startedAt)) return null;

  return {
    id: raw.id,
    departmentId: raw.departmentId,
    objective: raw.objective.slice(0, 240),
    startedAt: raw.startedAt,
    accumulatedPausedMs: Math.max(0, asFiniteNumber(raw.accumulatedPausedMs, 0)),
    pausedAt:
      typeof raw.pausedAt === 'number' && Number.isFinite(raw.pausedAt) ? raw.pausedAt : null,
    isPaused: Boolean(raw.isPaused),
    roadmapTaskId:
      typeof raw.roadmapTaskId === 'string' && raw.roadmapTaskId
        ? raw.roadmapTaskId.slice(0, 64)
        : null,
    updatedAt: asFiniteNumber(raw.updatedAt, raw.startedAt),
  };
}

export function sanitizeWeeklyLock(raw: unknown): WeeklyLock | null {
  if (!isRecord(raw)) return null;
  if (!isDateKey(raw.weekKey)) return null;
  return {
    weekKey: raw.weekKey,
    title: typeof raw.title === 'string' ? raw.title.slice(0, 160) : '',
    note: typeof raw.note === 'string' ? raw.note.slice(0, 500) : '',
    shipped: Boolean(raw.shipped),
    shippedAt:
      typeof raw.shippedAt === 'number' && Number.isFinite(raw.shippedAt) ? raw.shippedAt : null,
    updatedAt: asFiniteNumber(raw.updatedAt, Date.now()),
  };
}

export function sanitizeReview(raw: unknown): WeeklyReview | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  if (!isDateKey(raw.weekKey)) return null;
  const now = Date.now();
  return {
    id: raw.id,
    weekKey: raw.weekKey,
    shipped: typeof raw.shipped === 'string' ? raw.shipped.slice(0, 2000) : '',
    stalled: typeof raw.stalled === 'string' ? raw.stalled.slice(0, 2000) : '',
    nextFridayLock:
      typeof raw.nextFridayLock === 'string' ? raw.nextFridayLock.slice(0, 240) : '',
    createdAt: asFiniteNumber(raw.createdAt, now),
    updatedAt: asFiniteNumber(raw.updatedAt, now),
  };
}

export function sanitizeCustomMetric(raw: unknown): CustomMetric | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  if (typeof raw.name !== 'string' || !raw.name.trim()) return null;
  const now = Date.now();
  return {
    id: raw.id,
    name: raw.name.trim().slice(0, 80),
    unit: typeof raw.unit === 'string' ? raw.unit.trim().slice(0, 32) : '',
    departmentId: isDepartmentId(raw.departmentId) ? raw.departmentId : null,
    value: asFiniteNumber(raw.value, 0),
    createdAt: asFiniteNumber(raw.createdAt, now),
    updatedAt: asFiniteNumber(raw.updatedAt, now),
  };
}

export function sanitizeRoadmapProgress(raw: unknown): RoadmapWeekProgress | null {
  if (!isRecord(raw)) return null;
  if (!isDateKey(raw.weekKey)) return null;
  const selectedTier: CapacityTier = VALID_TIERS.includes(raw.selectedTier as CapacityTier)
    ? (raw.selectedTier as CapacityTier)
    : 'standard';
  const loadOverride: WeekLoadType | null =
    typeof raw.loadOverride === 'string' && VALID_LOADS.includes(raw.loadOverride as WeekLoadType)
      ? (raw.loadOverride as WeekLoadType)
      : null;
  const gateOutcome =
    raw.gateOutcome === 'passed' || raw.gateOutcome === 'failed' || raw.gateOutcome === 'deferred'
      ? raw.gateOutcome
      : null;

  return {
    weekKey: raw.weekKey,
    selectedTier,
    loadOverride,
    completedTaskIds: sanitizeStringArray(raw.completedTaskIds, 60, 64),
    skippedTaskIds: sanitizeStringArray(raw.skippedTaskIds, 60, 64),
    collapsedToFallback: Boolean(raw.collapsedToFallback),
    spendInr: Math.max(0, asFiniteNumber(raw.spendInr, 0)),
    blocker: typeof raw.blocker === 'string' ? raw.blocker.slice(0, 500) : '',
    evidencePath: typeof raw.evidencePath === 'string' ? raw.evidencePath.slice(0, 300) : '',
    gateOutcome,
    updatedAt: asFiniteNumber(raw.updatedAt, Date.now()),
  };
}

export function sanitizeDailyCheckIn(raw: unknown): DailyCheckIn | null {
  if (!isRecord(raw)) return null;
  if (!isDateKey(raw.dateKey)) return null;
  const energy =
    raw.energy === 'good' || raw.energy === 'tight' || raw.energy === 'drained'
      ? raw.energy
      : 'good';
  return {
    dateKey: raw.dateKey,
    topTarget: typeof raw.topTarget === 'string' ? raw.topTarget.slice(0, 240) : '',
    completed: Boolean(raw.completed),
    reflectionNote:
      typeof raw.reflectionNote === 'string' ? raw.reflectionNote.slice(0, 1000) : '',
    energy,
    updatedAt: asFiniteNumber(raw.updatedAt, Date.now()),
  };
}

export function sanitizeStructuredReview(raw: unknown): StructuredReview | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  const kind =
    raw.kind === 'monthly' || raw.kind === 'quarterly' || raw.kind === 'gate'
      ? raw.kind
      : null;
  if (!kind) return null;
  if (typeof raw.periodKey !== 'string' || !raw.periodKey) return null;

  const answers: Record<string, string> = {};
  if (isRecord(raw.answers)) {
    for (const [k, v] of Object.entries(raw.answers)) {
      if (typeof v === 'string' && Object.keys(answers).length < 25) {
        answers[k.slice(0, 64)] = v.slice(0, 1500);
      }
    }
  }
  const now = Date.now();
  return {
    id: raw.id.slice(0, 128),
    kind,
    periodKey: raw.periodKey.slice(0, 32),
    title: typeof raw.title === 'string' ? raw.title.slice(0, 160) : '',
    answers,
    spendInr:
      typeof raw.spendInr === 'number' && Number.isFinite(raw.spendInr)
        ? Math.max(0, raw.spendInr)
        : null,
    outcome: typeof raw.outcome === 'string' ? raw.outcome.slice(0, 64) : undefined,
    createdAt: asFiniteNumber(raw.createdAt, now),
    updatedAt: asFiniteNumber(raw.updatedAt, now),
  };
}

export function sanitizeNetworkContact(raw: unknown): NetworkContact | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  if (typeof raw.name !== 'string' || !raw.name.trim()) return null;
  const replyStatus =
    raw.replyStatus === 'waiting' ||
    raw.replyStatus === 'replied' ||
    raw.replyStatus === 'meeting' ||
    raw.replyStatus === 'archived'
      ? raw.replyStatus
      : 'waiting';
  const now = Date.now();
  return {
    id: raw.id.slice(0, 128),
    name: raw.name.trim().slice(0, 120),
    role: typeof raw.role === 'string' ? raw.role.slice(0, 120) : '',
    howKnown: typeof raw.howKnown === 'string' ? raw.howKnown.slice(0, 160) : '',
    lastContactDate: isDateKey(raw.lastContactDate) ? raw.lastContactDate : '',
    whatSent: typeof raw.whatSent === 'string' ? raw.whatSent.slice(0, 300) : '',
    replyStatus,
    nextFollowUpDate: isDateKey(raw.nextFollowUpDate) ? raw.nextFollowUpDate : '',
    notes: typeof raw.notes === 'string' ? raw.notes.slice(0, 500) : '',
    createdAt: asFiniteNumber(raw.createdAt, now),
    updatedAt: asFiniteNumber(raw.updatedAt, now),
  };
}

export function sanitizeFinanceEntry(raw: unknown): FinanceEntry | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  if (!isDateKey(raw.dateKey)) return null;
  const now = Date.now();
  return {
    id: raw.id.slice(0, 128),
    dateKey: raw.dateKey,
    projectTag: isProjectTag(raw.projectTag) ? raw.projectTag : 'ADMIN',
    description: typeof raw.description === 'string' ? raw.description.slice(0, 160) : '',
    amountInr: Math.max(0, asFiniteNumber(raw.amountInr, 0)),
    type: raw.type === 'income' ? 'income' : 'expense',
    createdAt: asFiniteNumber(raw.createdAt, now),
    updatedAt: asFiniteNumber(raw.updatedAt, now),
  };
}

export function sanitizeOpportunityRecord(raw: unknown): OpportunityRecord | null {
  if (!isRecord(raw)) return null;
  if (typeof raw.id !== 'string' || !raw.id) return null;
  const status: OpportunityStage = VALID_OPP_STAGES.includes(raw.status as OpportunityStage)
    ? (raw.status as OpportunityStage)
    : 'watching';
  return {
    id: raw.id.slice(0, 64),
    status,
    notes: typeof raw.notes === 'string' ? raw.notes.slice(0, 500) : '',
    updatedAt: asFiniteNumber(raw.updatedAt, Date.now()),
  };
}

export function sanitizeSettings(raw: unknown): StudioSettings {
  const defaults = createDefaultSettings();
  if (!isRecord(raw)) return defaults;
  const goal = asFiniteNumber(raw.weeklyGoalHours, defaults.weeklyGoalHours);
  const clampedGoal = Math.min(168, Math.max(0.5, goal));
  const rawTargets = isRecord(raw.departmentTargets) ? raw.departmentTargets : {};
  const departmentTargets = {
    writers_room: Math.min(100, Math.max(0, asFiniteNumber(rawTargets.writers_room, 40))),
    directors_chair: Math.min(100, Math.max(0, asFiniteNumber(rawTargets.directors_chair, 30))),
    actors_gym: Math.min(100, Math.max(0, asFiniteNumber(rawTargets.actors_gym, 15))),
    production_hustle: Math.min(100, Math.max(0, asFiniteNumber(rawTargets.production_hustle, 15))),
  };
  const hoursCardRange =
    raw.hoursCardRange === 'week' || raw.hoursCardRange === '7d' || raw.hoursCardRange === 'all'
      ? raw.hoursCardRange
      : 'week';

  return {
    weeklyGoalHours: clampedGoal,
    departmentTargets,
    hoursCardRange,
    updatedAt: asFiniteNumber(raw.updatedAt, 0),
  };
}

export function sanitizeSnapshot(raw: unknown): StudioDataSnapshot {
  const empty = createEmptySnapshot();
  if (!isRecord(raw)) return empty;

  const shifts: Shift[] = Array.isArray(raw.shifts)
    ? raw.shifts.map(sanitizeShift).filter((x): x is Shift => x !== null)
    : [];

  const weeklyLocks: Record<string, WeeklyLock> = {};
  if (isRecord(raw.weeklyLocks)) {
    for (const [k, v] of Object.entries(raw.weeklyLocks)) {
      const lock = sanitizeWeeklyLock(v);
      if (lock) weeklyLocks[lock.weekKey || k] = lock;
    }
  } else if (Array.isArray(raw.weeklyLocks)) {
    for (const v of raw.weeklyLocks) {
      const lock = sanitizeWeeklyLock(v);
      if (lock) weeklyLocks[lock.weekKey] = lock;
    }
  }

  const reviews: WeeklyReview[] = Array.isArray(raw.reviews)
    ? raw.reviews.map(sanitizeReview).filter((x): x is WeeklyReview => x !== null)
    : [];

  const customMetrics: CustomMetric[] = Array.isArray(raw.customMetrics)
    ? raw.customMetrics
        .map(sanitizeCustomMetric)
        .filter((x): x is CustomMetric => x !== null)
    : [];

  const roadmapProgress: Record<string, RoadmapWeekProgress> = {};
  if (isRecord(raw.roadmapProgress)) {
    for (const [k, v] of Object.entries(raw.roadmapProgress)) {
      const parsed = sanitizeRoadmapProgress(v);
      if (parsed) roadmapProgress[parsed.weekKey || k] = parsed;
    }
  }

  const dailyCheckIns: Record<string, DailyCheckIn> = {};
  if (isRecord(raw.dailyCheckIns)) {
    for (const [k, v] of Object.entries(raw.dailyCheckIns)) {
      const parsed = sanitizeDailyCheckIn(v);
      if (parsed) dailyCheckIns[parsed.dateKey || k] = parsed;
    }
  }

  const structuredReviews: StructuredReview[] = Array.isArray(raw.structuredReviews)
    ? raw.structuredReviews
        .map(sanitizeStructuredReview)
        .filter((x): x is StructuredReview => x !== null)
    : [];

  const networkContacts: NetworkContact[] = Array.isArray(raw.networkContacts)
    ? raw.networkContacts
        .map(sanitizeNetworkContact)
        .filter((x): x is NetworkContact => x !== null)
    : [];

  const financeEntries: FinanceEntry[] = Array.isArray(raw.financeEntries)
    ? raw.financeEntries
        .map(sanitizeFinanceEntry)
        .filter((x): x is FinanceEntry => x !== null)
    : [];

  const opportunityRecords: Record<string, OpportunityRecord> = {};
  if (isRecord(raw.opportunityRecords)) {
    for (const [k, v] of Object.entries(raw.opportunityRecords)) {
      const parsed = sanitizeOpportunityRecord(v);
      if (parsed) opportunityRecords[parsed.id || k] = parsed;
    }
  }

  const completedResourceIds = sanitizeStringArray(raw.completedResourceIds, 100, 64);
  const activeShift = sanitizeActiveShift(raw.activeShift);
  const settings = sanitizeSettings(raw.settings);

  shifts.sort((a, b) => b.endedAt - a.endedAt);
  reviews.sort((a, b) => b.weekKey.localeCompare(a.weekKey) || b.updatedAt - a.updatedAt);
  structuredReviews.sort((a, b) => b.updatedAt - a.updatedAt);
  networkContacts.sort((a, b) => b.updatedAt - a.updatedAt);
  financeEntries.sort((a, b) => b.dateKey.localeCompare(a.dateKey) || b.updatedAt - a.updatedAt);

  return {
    shifts,
    weeklyLocks,
    reviews,
    customMetrics,
    activeShift,
    settings,
    roadmapProgress,
    dailyCheckIns,
    structuredReviews,
    networkContacts,
    financeEntries,
    opportunityRecords,
    completedResourceIds,
  };
}

export function buildBackupPayload(snapshot: StudioDataSnapshot): StudioBackupPayload {
  return {
    app: 'studio-clock',
    schemaVersion: SCHEMA_VERSION,
    exportedAt: Date.now(),
    shifts: snapshot.shifts,
    weeklyLocks: snapshot.weeklyLocks,
    reviews: snapshot.reviews,
    customMetrics: snapshot.customMetrics,
    activeShift: snapshot.activeShift,
    settings: snapshot.settings,
    roadmapProgress: snapshot.roadmapProgress,
    dailyCheckIns: snapshot.dailyCheckIns,
    structuredReviews: snapshot.structuredReviews,
    networkContacts: snapshot.networkContacts,
    financeEntries: snapshot.financeEntries,
    opportunityRecords: snapshot.opportunityRecords,
    completedResourceIds: snapshot.completedResourceIds,
  };
}

export function parseBackupJson(text: string): StudioBackupPayload {
  let parsed: unknown;
  try {
    parsed = JSON.parse(text);
  } catch {
    throw new Error('Invalid JSON file.');
  }
  if (!isRecord(parsed)) {
    throw new Error('Backup file must be a JSON object.');
  }
  const hasStudioShape =
    parsed.app === 'studio-clock' ||
    Array.isArray(parsed.shifts) ||
    isRecord(parsed.settings) ||
    Array.isArray(parsed.customMetrics);
  if (!hasStudioShape) {
    throw new Error('This file does not look like a Studio Clock backup.');
  }
  const snapshot = sanitizeSnapshot(parsed);
  return {
    app: 'studio-clock',
    schemaVersion: SCHEMA_VERSION,
    exportedAt: asFiniteNumber(parsed.exportedAt, Date.now()),
    ...snapshot,
  };
}

export function downloadJsonFile(data: unknown, filename: string): void {
  const blob = new Blob([JSON.stringify(data, null, 2)], {
    type: 'application/json',
  });
  const url = URL.createObjectURL(blob);
  const a = document.createElement('a');
  a.href = url;
  a.download = filename;
  document.body.appendChild(a);
  a.click();
  document.body.removeChild(a);
  URL.revokeObjectURL(url);
}
