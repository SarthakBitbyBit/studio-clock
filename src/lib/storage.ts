import { createDefaultSettings, DEPARTMENT_IDS, SCHEMA_VERSION, STORAGE_KEYS } from '../constants';
import type {
  ActiveShift,
  CustomMetric,
  DepartmentId,
  Shift,
  ShiftOutcome,
  StudioBackupPayload,
  StudioDataSnapshot,
  StudioSettings,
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
    if (mirroredActive && (!snapshot.activeShift || mirroredActive.updatedAt >= snapshot.activeShift.updatedAt)) {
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

  const activeShift = sanitizeActiveShift(raw.activeShift);
  const settings = sanitizeSettings(raw.settings);

  shifts.sort((a, b) => b.endedAt - a.endedAt);
  reviews.sort((a, b) => b.weekKey.localeCompare(a.weekKey) || b.updatedAt - a.updatedAt);

  return {
    shifts,
    weeklyLocks,
    reviews,
    customMetrics,
    activeShift,
    settings,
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
