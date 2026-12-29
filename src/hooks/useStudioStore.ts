import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { onAuthStateChanged, type User } from 'firebase/auth';
import {
  collection,
  deleteDoc,
  doc,
  onSnapshot,
  setDoc,
  writeBatch,
  type Firestore,
} from 'firebase/firestore';
import { createDefaultSettings } from '../constants';
import { ROADMAP_TASK_LOOKUP } from '../data/roadmap';
import { getNextWeekKey, toDateKey } from '../lib/date';
import {
  auth,
  consumeRedirectResult,
  db,
  isFirebaseConfigured,
  signInWithGoogle,
  signOutUser,
} from '../lib/firebase';
import {
  buildBackupPayload,
  createEmptySnapshot,
  downloadJsonFile,
  generateId,
  loadLocalModeChosen,
  loadLocalSnapshot,
  sanitizeActiveShift,
  sanitizeCustomMetric,
  sanitizeDailyCheckIn,
  sanitizeFinanceEntry,
  sanitizeNetworkContact,
  sanitizeOpportunityRecord,
  sanitizeReview,
  sanitizeRoadmapProgress,
  sanitizeSettings,
  sanitizeShift,
  sanitizeStructuredReview,
  sanitizeWeeklyLock,
  saveActiveShiftLocal,
  saveLocalModeChosen,
  saveLocalSnapshot,
} from '../lib/storage';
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
  SyncStatus,
  WeekLoadType,
  WeeklyLock,
  WeeklyReview,
} from '../types';

function cleanShiftDoc(shift: Shift): Record<string, unknown> {
  return {
    id: shift.id,
    departmentId: shift.departmentId,
    objective: shift.objective.slice(0, 240),
    startedAt: shift.startedAt,
    endedAt: shift.endedAt,
    durationMs: Math.max(0, Math.round(shift.durationMs)),
    dateKey: shift.dateKey,
    outcome: shift.outcome,
    wrapNote: (shift.wrapNote ?? '').slice(0, 500),
    outputMetricId: shift.outputMetricId ?? null,
    outputValue:
      typeof shift.outputValue === 'number' && Number.isFinite(shift.outputValue)
        ? shift.outputValue
        : null,
    roadmapTaskId: shift.roadmapTaskId ?? null,
    createdAt: shift.createdAt,
    updatedAt: shift.updatedAt,
  };
}

function cleanActiveShiftDoc(shift: ActiveShift): Record<string, unknown> {
  return {
    id: shift.id,
    departmentId: shift.departmentId,
    objective: shift.objective.slice(0, 240),
    startedAt: shift.startedAt,
    accumulatedPausedMs: Math.max(0, Math.round(shift.accumulatedPausedMs)),
    pausedAt: shift.pausedAt ?? null,
    isPaused: Boolean(shift.isPaused),
    roadmapTaskId: shift.roadmapTaskId ?? null,
    updatedAt: shift.updatedAt,
  };
}

function cleanWeeklyLockDoc(lock: WeeklyLock): Record<string, unknown> {
  return {
    weekKey: lock.weekKey,
    title: lock.title.slice(0, 160),
    note: (lock.note ?? '').slice(0, 500),
    shipped: Boolean(lock.shipped),
    shippedAt: lock.shippedAt ?? null,
    updatedAt: lock.updatedAt,
  };
}

function cleanReviewDoc(review: WeeklyReview): Record<string, unknown> {
  return {
    id: review.id,
    weekKey: review.weekKey,
    shipped: review.shipped.slice(0, 2000),
    stalled: review.stalled.slice(0, 2000),
    nextFridayLock: review.nextFridayLock.slice(0, 240),
    createdAt: review.createdAt,
    updatedAt: review.updatedAt,
  };
}

function cleanMetricDoc(metric: CustomMetric): Record<string, unknown> {
  return {
    id: metric.id,
    name: metric.name.slice(0, 80),
    unit: metric.unit.slice(0, 32),
    departmentId: metric.departmentId ?? null,
    value: Number.isFinite(metric.value) ? metric.value : 0,
    createdAt: metric.createdAt,
    updatedAt: metric.updatedAt,
  };
}

function cleanSettingsDoc(settings: StudioSettings): Record<string, unknown> {
  return {
    weeklyGoalHours: Math.min(168, Math.max(0.5, settings.weeklyGoalHours)),
    departmentTargets: {
      writers_room: settings.departmentTargets.writers_room,
      directors_chair: settings.departmentTargets.directors_chair,
      actors_gym: settings.departmentTargets.actors_gym,
      production_hustle: settings.departmentTargets.production_hustle,
    },
    hoursCardRange: settings.hoursCardRange ?? 'week',
    updatedAt: settings.updatedAt,
  };
}

function cleanRoadmapProgressDoc(p: RoadmapWeekProgress): Record<string, unknown> {
  return {
    weekKey: p.weekKey,
    selectedTier: p.selectedTier,
    loadOverride: p.loadOverride ?? null,
    completedTaskIds: p.completedTaskIds.slice(0, 60),
    skippedTaskIds: p.skippedTaskIds.slice(0, 60),
    collapsedToFallback: Boolean(p.collapsedToFallback),
    spendInr: Math.max(0, Math.min(1000000000, p.spendInr)),
    blocker: (p.blocker ?? '').slice(0, 500),
    evidencePath: (p.evidencePath ?? '').slice(0, 300),
    gateOutcome: p.gateOutcome ?? null,
    updatedAt: p.updatedAt,
  };
}

function cleanDailyCheckInDoc(c: DailyCheckIn): Record<string, unknown> {
  return {
    dateKey: c.dateKey,
    topTarget: c.topTarget.slice(0, 240),
    completed: Boolean(c.completed),
    reflectionNote: c.reflectionNote.slice(0, 1000),
    energy: c.energy,
    updatedAt: c.updatedAt,
  };
}

function cleanStructuredReviewDoc(r: StructuredReview): Record<string, unknown> {
  const answers: Record<string, string> = {};
  for (const [k, v] of Object.entries(r.answers)) {
    if (Object.keys(answers).length < 25) {
      answers[k.slice(0, 64)] = String(v).slice(0, 1500);
    }
  }
  return {
    id: r.id,
    kind: r.kind,
    periodKey: r.periodKey.slice(0, 32),
    title: r.title.slice(0, 160),
    answers,
    spendInr: typeof r.spendInr === 'number' && Number.isFinite(r.spendInr) ? Math.max(0, r.spendInr) : null,
    outcome: (r.outcome ?? '').slice(0, 64),
    createdAt: r.createdAt,
    updatedAt: r.updatedAt,
  };
}

function cleanNetworkContactDoc(c: NetworkContact): Record<string, unknown> {
  return {
    id: c.id,
    name: c.name.slice(0, 120),
    role: c.role.slice(0, 120),
    howKnown: c.howKnown.slice(0, 160),
    lastContactDate: c.lastContactDate.slice(0, 10),
    whatSent: c.whatSent.slice(0, 300),
    replyStatus: c.replyStatus,
    nextFollowUpDate: c.nextFollowUpDate.slice(0, 10),
    notes: c.notes.slice(0, 500),
    createdAt: c.createdAt,
    updatedAt: c.updatedAt,
  };
}

function cleanFinanceEntryDoc(f: FinanceEntry): Record<string, unknown> {
  return {
    id: f.id,
    dateKey: f.dateKey,
    projectTag: f.projectTag,
    description: f.description.slice(0, 160),
    amountInr: Math.max(0, Math.min(1000000000, f.amountInr)),
    type: f.type,
    createdAt: f.createdAt,
    updatedAt: f.updatedAt,
  };
}

function cleanOpportunityRecordDoc(o: OpportunityRecord): Record<string, unknown> {
  return {
    id: o.id.slice(0, 64),
    status: o.status,
    notes: o.notes.slice(0, 500),
    updatedAt: o.updatedAt,
  };
}

async function commitBatchedWrites(
  firestore: Firestore,
  ops: Array<(batch: ReturnType<typeof writeBatch>) => void>,
): Promise<void> {
  const chunkSize = 400;
  for (let i = 0; i < ops.length; i += chunkSize) {
    const batch = writeBatch(firestore);
    for (const op of ops.slice(i, i + chunkSize)) {
      op(batch);
    }
    await batch.commit();
  }
}

export interface SaveShiftInput {
  id?: string;
  departmentId: DepartmentId;
  objective: string;
  startedAt: number;
  endedAt: number;
  durationMs: number;
  dateKey: string;
  outcome: ShiftOutcome;
  wrapNote: string;
  outputMetricId?: string | null;
  outputValue?: number | null;
  roadmapTaskId?: string | null;
  createdAt?: number;
}

export interface ClockOutInput {
  outcome: ShiftOutcome;
  wrapNote: string;
  outputMetricId: string | null;
  outputValue: number | null;
  endedAt?: number;
}

export function useStudioStore() {
  const [user, setUser] = useState<User | null>(null);
  const [authReady, setAuthReady] = useState(!isFirebaseConfigured);
  const [localMode, setLocalMode] = useState(() =>
    !isFirebaseConfigured ? true : loadLocalModeChosen(),
  );
  const [authError, setAuthError] = useState<string | null>(null);
  const [isOnline, setIsOnline] = useState(() =>
    typeof navigator !== 'undefined' ? navigator.onLine : true,
  );
  const [pendingMap, setPendingMap] = useState<Record<string, boolean>>({});
  const [data, setData] = useState<StudioDataSnapshot>(() => loadLocalSnapshot());
  const dataRef = useRef(data);
  dataRef.current = data;

  const [localDraftCount, setLocalDraftCount] = useState(0);

  useEffect(() => {
    const handleOnline = () => setIsOnline(true);
    const handleOffline = () => setIsOnline(false);
    window.addEventListener('online', handleOnline);
    window.addEventListener('offline', handleOffline);
    return () => {
      window.removeEventListener('online', handleOnline);
      window.removeEventListener('offline', handleOffline);
    };
  }, []);

  useEffect(() => {
    if (!isFirebaseConfigured || !auth) {
      setAuthReady(true);
      return;
    }
    void consumeRedirectResult();
    const unsub = onAuthStateChanged(auth, (nextUser) => {
      setUser(nextUser);
      setAuthReady(true);
      if (nextUser) setAuthError(null);
    });
    return () => unsub();
  }, []);

  useEffect(() => {
    if (!user) {
      saveLocalSnapshot(data);
    } else {
      saveActiveShiftLocal(data.activeShift);
    }
  }, [data, user]);

  useEffect(() => {
    if (!user || !db) {
      setPendingMap({});
      return;
    }

    const uid = user.uid;
    const localBeforeSignIn = loadLocalSnapshot();
    const localItemTotal =
      localBeforeSignIn.shifts.length +
      localBeforeSignIn.reviews.length +
      localBeforeSignIn.customMetrics.length +
      Object.keys(localBeforeSignIn.roadmapProgress).length +
      localBeforeSignIn.networkContacts.length +
      localBeforeSignIn.financeEntries.length;
    setLocalDraftCount(localItemTotal);

    const markPending = (key: string, hasPending: boolean) => {
      setPendingMap((prev) => {
        if (prev[key] === hasPending) return prev;
        return { ...prev, [key]: hasPending };
      });
    };

    const unsubs: Array<() => void> = [];

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'shifts'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('shifts', snap.metadata.hasPendingWrites);
          const shifts: Shift[] = [];
          snap.forEach((docSnap) => {
            const parsed = sanitizeShift(docSnap.data());
            if (parsed) shifts.push(parsed);
          });
          shifts.sort((a, b) => b.endedAt - a.endedAt);
          setData((prev) => ({ ...prev, shifts }));
        },
        (err) => console.warn('Shifts snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'weeklyLocks'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('weeklyLocks', snap.metadata.hasPendingWrites);
          const weeklyLocks: Record<string, WeeklyLock> = {};
          snap.forEach((docSnap) => {
            const parsed = sanitizeWeeklyLock(docSnap.data());
            if (parsed) weeklyLocks[parsed.weekKey] = parsed;
          });
          setData((prev) => ({ ...prev, weeklyLocks }));
        },
        (err) => console.warn('WeeklyLocks snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'reviews'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('reviews', snap.metadata.hasPendingWrites);
          const reviews: WeeklyReview[] = [];
          snap.forEach((docSnap) => {
            const parsed = sanitizeReview(docSnap.data());
            if (parsed) reviews.push(parsed);
          });
          reviews.sort((a, b) => b.weekKey.localeCompare(a.weekKey) || b.updatedAt - a.updatedAt);
          setData((prev) => ({ ...prev, reviews }));
        },
        (err) => console.warn('Reviews snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'customMetrics'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('customMetrics', snap.metadata.hasPendingWrites);
          const customMetrics: CustomMetric[] = [];
          snap.forEach((docSnap) => {
            const parsed = sanitizeCustomMetric(docSnap.data());
            if (parsed) customMetrics.push(parsed);
          });
          customMetrics.sort((a, b) => a.createdAt - b.createdAt);
          setData((prev) => ({ ...prev, customMetrics }));
        },
        (err) => console.warn('CustomMetrics snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'roadmapProgress'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('roadmapProgress', snap.metadata.hasPendingWrites);
          const roadmapProgress: Record<string, RoadmapWeekProgress> = {};
          snap.forEach((docSnap) => {
            const parsed = sanitizeRoadmapProgress(docSnap.data());
            if (parsed) roadmapProgress[parsed.weekKey] = parsed;
          });
          setData((prev) => ({ ...prev, roadmapProgress }));
        },
        (err) => console.warn('RoadmapProgress snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'dailyCheckIns'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('dailyCheckIns', snap.metadata.hasPendingWrites);
          const dailyCheckIns: Record<string, DailyCheckIn> = {};
          snap.forEach((docSnap) => {
            const parsed = sanitizeDailyCheckIn(docSnap.data());
            if (parsed) dailyCheckIns[parsed.dateKey] = parsed;
          });
          setData((prev) => ({ ...prev, dailyCheckIns }));
        },
        (err) => console.warn('DailyCheckIns snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'structuredReviews'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('structuredReviews', snap.metadata.hasPendingWrites);
          const structuredReviews: StructuredReview[] = [];
          snap.forEach((docSnap) => {
            const parsed = sanitizeStructuredReview(docSnap.data());
            if (parsed) structuredReviews.push(parsed);
          });
          structuredReviews.sort((a, b) => b.updatedAt - a.updatedAt);
          setData((prev) => ({ ...prev, structuredReviews }));
        },
        (err) => console.warn('StructuredReviews snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'networkContacts'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('networkContacts', snap.metadata.hasPendingWrites);
          const networkContacts: NetworkContact[] = [];
          snap.forEach((docSnap) => {
            const parsed = sanitizeNetworkContact(docSnap.data());
            if (parsed) networkContacts.push(parsed);
          });
          networkContacts.sort((a, b) => b.updatedAt - a.updatedAt);
          setData((prev) => ({ ...prev, networkContacts }));
        },
        (err) => console.warn('NetworkContacts snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'financeEntries'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('financeEntries', snap.metadata.hasPendingWrites);
          const financeEntries: FinanceEntry[] = [];
          snap.forEach((docSnap) => {
            const parsed = sanitizeFinanceEntry(docSnap.data());
            if (parsed) financeEntries.push(parsed);
          });
          financeEntries.sort((a, b) => b.dateKey.localeCompare(a.dateKey) || b.updatedAt - a.updatedAt);
          setData((prev) => ({ ...prev, financeEntries }));
        },
        (err) => console.warn('FinanceEntries snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        collection(db, 'users', uid, 'opportunityRecords'),
        { includeMetadataChanges: true },
        (snap) => {
          markPending('opportunityRecords', snap.metadata.hasPendingWrites);
          const opportunityRecords: Record<string, OpportunityRecord> = {};
          snap.forEach((docSnap) => {
            const parsed = sanitizeOpportunityRecord(docSnap.data());
            if (parsed) opportunityRecords[parsed.id] = parsed;
          });
          setData((prev) => ({ ...prev, opportunityRecords }));
        },
        (err) => console.warn('OpportunityRecords snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        doc(db, 'users', uid, 'careerState', 'resources'),
        { includeMetadataChanges: true },
        (docSnap) => {
          markPending('careerState', docSnap.metadata.hasPendingWrites);
          const raw = docSnap.exists() ? docSnap.data()?.completedResourceIds : [];
          const completedResourceIds = Array.isArray(raw)
            ? raw.filter((x): x is string => typeof x === 'string')
            : [];
          setData((prev) => ({ ...prev, completedResourceIds }));
        },
        (err) => console.warn('CareerState snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        doc(db, 'users', uid, 'activeShift', 'current'),
        { includeMetadataChanges: true },
        (docSnap) => {
          markPending('activeShift', docSnap.metadata.hasPendingWrites);
          const remote = docSnap.exists() ? sanitizeActiveShift(docSnap.data()) : null;
          setData((prev) => ({ ...prev, activeShift: remote }));
        },
        (err) => console.warn('ActiveShift snapshot error:', err),
      ),
    );

    unsubs.push(
      onSnapshot(
        doc(db, 'users', uid, 'settings', 'preferences'),
        { includeMetadataChanges: true },
        (docSnap) => {
          markPending('settings', docSnap.metadata.hasPendingWrites);
          const settings = docSnap.exists()
            ? sanitizeSettings(docSnap.data())
            : createDefaultSettings();
          setData((prev) => ({ ...prev, settings }));
        },
        (err) => console.warn('Settings snapshot error:', err),
      ),
    );

    return () => {
      for (const unsub of unsubs) unsub();
    };
  }, [user]);

  const hasPendingWrites = useMemo(
    () => Object.values(pendingMap).some(Boolean),
    [pendingMap],
  );

  const syncStatus: SyncStatus = useMemo(() => {
    if (!isOnline) return 'offline';
    if (!isFirebaseConfigured || !user) return 'local';
    if (hasPendingWrites) return 'syncing';
    return 'synced';
  }, [isOnline, user, hasPendingWrites]);

  const handleSignIn = useCallback(async () => {
    setAuthError(null);
    try {
      await signInWithGoogle();
      setLocalMode(false);
      saveLocalModeChosen(false);
    } catch (err) {
      const message = err instanceof Error ? err.message : 'Unable to sign in with Google.';
      setAuthError(message);
      throw err;
    }
  }, []);

  const continueLocally = useCallback(() => {
    setLocalMode(true);
    saveLocalModeChosen(true);
  }, []);

  const handleSignOut = useCallback(async () => {
    await signOutUser();
    setUser(null);
    setLocalMode(true);
    saveLocalModeChosen(true);
    setData(loadLocalSnapshot());
  }, []);

  // ---------- Roadmap Week Progress Helpers ----------
  const upsertWeekProgress = useCallback(
    async (
      weekKey: string,
      updater: (current: RoadmapWeekProgress) => RoadmapWeekProgress,
    ) => {
      const now = Date.now();
      const base: RoadmapWeekProgress = dataRef.current.roadmapProgress[weekKey] ?? {
        weekKey,
        selectedTier: 'standard',
        loadOverride: null,
        completedTaskIds: [],
        skippedTaskIds: [],
        collapsedToFallback: false,
        spendInr: 0,
        blocker: '',
        evidencePath: '',
        gateOutcome: null,
        updatedAt: now,
      };
      const next: RoadmapWeekProgress = {
        ...updater(base),
        weekKey,
        updatedAt: now,
      };
      setData((prev) => ({
        ...prev,
        roadmapProgress: { ...prev.roadmapProgress, [weekKey]: next },
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'roadmapProgress', weekKey),
          cleanRoadmapProgressDoc(next),
        );
      }
      return next;
    },
    [user],
  );

  const setWeekTier = useCallback(
    async (weekKey: string, tier: CapacityTier) => {
      await upsertWeekProgress(weekKey, (cur) => ({ ...cur, selectedTier: tier }));
    },
    [upsertWeekProgress],
  );

  const setWeekLoadOverride = useCallback(
    async (weekKey: string, loadOverride: WeekLoadType | null) => {
      await upsertWeekProgress(weekKey, (cur) => ({ ...cur, loadOverride }));
    },
    [upsertWeekProgress],
  );

  const toggleRoadmapTask = useCallback(
    async (weekKey: string, taskId: string, forceDone?: boolean) => {
      await upsertWeekProgress(weekKey, (cur) => {
        const doneSet = new Set(cur.completedTaskIds);
        const skipSet = new Set(cur.skippedTaskIds);
        const shouldComplete = forceDone !== undefined ? forceDone : !doneSet.has(taskId);
        if (shouldComplete) {
          doneSet.add(taskId);
          skipSet.delete(taskId);
        } else {
          doneSet.delete(taskId);
        }
        return {
          ...cur,
          completedTaskIds: Array.from(doneSet),
          skippedTaskIds: Array.from(skipSet),
        };
      });
    },
    [upsertWeekProgress],
  );

  const skipRoadmapTask = useCallback(
    async (weekKey: string, taskId: string) => {
      await upsertWeekProgress(weekKey, (cur) => {
        const doneSet = new Set(cur.completedTaskIds);
        const skipSet = new Set(cur.skippedTaskIds);
        if (skipSet.has(taskId)) skipSet.delete(taskId);
        else {
          skipSet.add(taskId);
          doneSet.delete(taskId);
        }
        return {
          ...cur,
          completedTaskIds: Array.from(doneSet),
          skippedTaskIds: Array.from(skipSet),
        };
      });
    },
    [upsertWeekProgress],
  );

  const collapseWeekToFallback = useCallback(
    async (weekKey: string) => {
      await upsertWeekProgress(weekKey, (cur) => ({
        ...cur,
        selectedTier: 'low',
        collapsedToFallback: true,
      }));
    },
    [upsertWeekProgress],
  );

  const saveWeekGateOutcome = useCallback(
    async (
      weekKey: string,
      gateOutcome: 'passed' | 'failed' | 'deferred',
      evidencePath?: string,
    ) => {
      await upsertWeekProgress(weekKey, (cur) => ({
        ...cur,
        gateOutcome,
        evidencePath: evidencePath !== undefined ? evidencePath : cur.evidencePath,
      }));
    },
    [upsertWeekProgress],
  );

  // ---------- Active Shift Actions ----------
  const startShift = useCallback(
    async (
      departmentId: DepartmentId,
      objective: string,
      roadmapTaskId: string | null = null,
    ) => {
      const now = Date.now();
      const activeShift: ActiveShift = {
        id: generateId('shift'),
        departmentId,
        objective: objective.trim().slice(0, 240) || 'Focused studio session',
        startedAt: now,
        accumulatedPausedMs: 0,
        pausedAt: null,
        isPaused: false,
        roadmapTaskId,
        updatedAt: now,
      };
      setData((prev) => ({ ...prev, activeShift }));
      saveActiveShiftLocal(activeShift);
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'activeShift', 'current'),
          cleanActiveShiftDoc(activeShift),
        );
      }
    },
    [user],
  );

  const togglePauseShift = useCallback(async () => {
    const current = dataRef.current.activeShift;
    if (!current) return;
    const now = Date.now();
    const updated: ActiveShift = current.isPaused
      ? {
          ...current,
          isPaused: false,
          accumulatedPausedMs:
            current.accumulatedPausedMs +
            (current.pausedAt ? Math.max(0, now - current.pausedAt) : 0),
          pausedAt: null,
          updatedAt: now,
        }
      : {
          ...current,
          isPaused: true,
          pausedAt: now,
          updatedAt: now,
        };
    setData((prev) => ({ ...prev, activeShift: updated }));
    saveActiveShiftLocal(updated);
    if (user && db) {
      await setDoc(
        doc(db, 'users', user.uid, 'activeShift', 'current'),
        cleanActiveShiftDoc(updated),
      );
    }
  }, [user]);

  const discardActiveShift = useCallback(async () => {
    setData((prev) => ({ ...prev, activeShift: null }));
    saveActiveShiftLocal(null);
    if (user && db) {
      await deleteDoc(doc(db, 'users', user.uid, 'activeShift', 'current'));
    }
  }, [user]);

  const completeActiveShift = useCallback(
    async (input: ClockOutInput) => {
      const current = dataRef.current.activeShift;
      if (!current) return;
      const now = input.endedAt ?? Date.now();
      const totalPaused =
        current.accumulatedPausedMs +
        (current.isPaused && current.pausedAt ? Math.max(0, now - current.pausedAt) : 0);
      const durationMs = Math.max(0, now - current.startedAt - totalPaused);

      const newShift: Shift = {
        id: current.id,
        departmentId: current.departmentId,
        objective: current.objective,
        startedAt: current.startedAt,
        endedAt: now,
        durationMs,
        dateKey: toDateKey(now),
        outcome: input.outcome,
        wrapNote: input.wrapNote.trim().slice(0, 500),
        outputMetricId: input.outputMetricId,
        outputValue:
          input.outputMetricId &&
          typeof input.outputValue === 'number' &&
          Number.isFinite(input.outputValue)
            ? input.outputValue
            : null,
        roadmapTaskId: current.roadmapTaskId ?? null,
        createdAt: now,
        updatedAt: now,
      };

      let updatedMetric: CustomMetric | null = null;
      if (
        newShift.outputMetricId &&
        typeof newShift.outputValue === 'number' &&
        newShift.outputValue !== 0
      ) {
        const existing = dataRef.current.customMetrics.find(
          (m) => m.id === newShift.outputMetricId,
        );
        if (existing) {
          updatedMetric = {
            ...existing,
            value: Math.round((existing.value + newShift.outputValue) * 100) / 100,
            updatedAt: now,
          };
        }
      }

      let updatedProgress: RoadmapWeekProgress | null = null;
      if (input.outcome === 'yes' && current.roadmapTaskId) {
        const lookup = ROADMAP_TASK_LOOKUP[current.roadmapTaskId];
        if (lookup) {
          const wk = lookup.week.weekKey;
          const existingProg: RoadmapWeekProgress = dataRef.current.roadmapProgress[wk] ?? {
            weekKey: wk,
            selectedTier: 'standard',
            loadOverride: null,
            completedTaskIds: [],
            skippedTaskIds: [],
            collapsedToFallback: false,
            spendInr: 0,
            blocker: '',
            evidencePath: '',
            gateOutcome: null,
            updatedAt: now,
          };
          const doneSet = new Set(existingProg.completedTaskIds);
          doneSet.add(current.roadmapTaskId);
          const skipSet = new Set(existingProg.skippedTaskIds);
          skipSet.delete(current.roadmapTaskId);
          updatedProgress = {
            ...existingProg,
            completedTaskIds: Array.from(doneSet),
            skippedTaskIds: Array.from(skipSet),
            updatedAt: now,
          };
        }
      }

      setData((prev) => {
        const nextShifts = [newShift, ...prev.shifts.filter((s) => s.id !== newShift.id)].sort(
          (a, b) => b.endedAt - a.endedAt,
        );
        const nextMetrics = updatedMetric
          ? prev.customMetrics.map((m) => (m.id === updatedMetric!.id ? updatedMetric! : m))
          : prev.customMetrics;
        const nextRoadmapProgress = updatedProgress
          ? { ...prev.roadmapProgress, [updatedProgress.weekKey]: updatedProgress }
          : prev.roadmapProgress;
        return {
          ...prev,
          shifts: nextShifts,
          customMetrics: nextMetrics,
          roadmapProgress: nextRoadmapProgress,
          activeShift: null,
        };
      });
      saveActiveShiftLocal(null);

      if (user && db) {
        const batch = writeBatch(db);
        batch.set(doc(db, 'users', user.uid, 'shifts', newShift.id), cleanShiftDoc(newShift));
        batch.delete(doc(db, 'users', user.uid, 'activeShift', 'current'));
        if (updatedMetric) {
          batch.set(
            doc(db, 'users', user.uid, 'customMetrics', updatedMetric.id),
            cleanMetricDoc(updatedMetric),
          );
        }
        if (updatedProgress) {
          batch.set(
            doc(db, 'users', user.uid, 'roadmapProgress', updatedProgress.weekKey),
            cleanRoadmapProgressDoc(updatedProgress),
          );
        }
        await batch.commit();
      }
    },
    [user],
  );

  // ---------- Shift CRUD ----------
  const saveShift = useCallback(
    async (input: SaveShiftInput) => {
      const now = Date.now();
      const shift: Shift = {
        id: input.id ?? generateId('shift'),
        departmentId: input.departmentId,
        objective: input.objective.trim().slice(0, 240) || 'Studio session',
        startedAt: input.startedAt,
        endedAt: input.endedAt,
        durationMs: Math.max(0, Math.round(input.durationMs)),
        dateKey: input.dateKey,
        outcome: input.outcome,
        wrapNote: input.wrapNote.trim().slice(0, 500),
        outputMetricId: input.outputMetricId ?? null,
        outputValue:
          typeof input.outputValue === 'number' && Number.isFinite(input.outputValue)
            ? input.outputValue
            : null,
        roadmapTaskId: input.roadmapTaskId ?? null,
        createdAt: input.createdAt ?? now,
        updatedAt: now,
      };
      setData((prev) => {
        const next = [shift, ...prev.shifts.filter((s) => s.id !== shift.id)].sort(
          (a, b) => b.endedAt - a.endedAt,
        );
        return { ...prev, shifts: next };
      });
      if (user && db) {
        await setDoc(doc(db, 'users', user.uid, 'shifts', shift.id), cleanShiftDoc(shift));
      }
    },
    [user],
  );

  const deleteShift = useCallback(
    async (shiftId: string) => {
      setData((prev) => ({
        ...prev,
        shifts: prev.shifts.filter((s) => s.id !== shiftId),
      }));
      if (user && db) {
        await deleteDoc(doc(db, 'users', user.uid, 'shifts', shiftId));
      }
    },
    [user],
  );

  // ---------- Friday Lock ----------
  const saveWeeklyLock = useCallback(
    async (lock: Omit<WeeklyLock, 'updatedAt'>) => {
      const next: WeeklyLock = {
        weekKey: lock.weekKey,
        title: lock.title.trim().slice(0, 160),
        note: (lock.note ?? '').trim().slice(0, 500),
        shipped: Boolean(lock.shipped),
        shippedAt: lock.shipped ? (lock.shippedAt ?? Date.now()) : null,
        updatedAt: Date.now(),
      };
      setData((prev) => ({
        ...prev,
        weeklyLocks: { ...prev.weeklyLocks, [next.weekKey]: next },
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'weeklyLocks', next.weekKey),
          cleanWeeklyLockDoc(next),
        );
      }
    },
    [user],
  );

  const toggleWeeklyLockShipped = useCallback(
    async (weekKey: string) => {
      const existing = dataRef.current.weeklyLocks[weekKey];
      const nextShipped = !(existing?.shipped ?? false);
      await saveWeeklyLock({
        weekKey,
        title: existing?.title ?? '',
        note: existing?.note ?? '',
        shipped: nextShipped,
        shippedAt: nextShipped ? Date.now() : null,
      });
    },
    [saveWeeklyLock],
  );

  // ---------- Weekly Reviews ----------
  const saveReview = useCallback(
    async (input: {
      id?: string;
      weekKey: string;
      shipped: string;
      stalled: string;
      nextFridayLock: string;
      syncNextLock?: boolean;
      createdAt?: number;
    }) => {
      const now = Date.now();
      const review: WeeklyReview = {
        id: input.id ?? input.weekKey,
        weekKey: input.weekKey,
        shipped: input.shipped.trim().slice(0, 2000),
        stalled: input.stalled.trim().slice(0, 2000),
        nextFridayLock: input.nextFridayLock.trim().slice(0, 240),
        createdAt: input.createdAt ?? now,
        updatedAt: now,
      };

      const nextWeekKey = getNextWeekKey(input.weekKey);
      const shouldSeedNextLock = Boolean(input.syncNextLock && review.nextFridayLock);
      const nextLock: WeeklyLock | null = shouldSeedNextLock
        ? {
            weekKey: nextWeekKey,
            title: review.nextFridayLock.slice(0, 160),
            note: dataRef.current.weeklyLocks[nextWeekKey]?.note ?? '',
            shipped: dataRef.current.weeklyLocks[nextWeekKey]?.shipped ?? false,
            shippedAt: dataRef.current.weeklyLocks[nextWeekKey]?.shippedAt ?? null,
            updatedAt: now,
          }
        : null;

      setData((prev) => {
        const nextReviews = [review, ...prev.reviews.filter((r) => r.id !== review.id)].sort(
          (a, b) => b.weekKey.localeCompare(a.weekKey) || b.updatedAt - a.updatedAt,
        );
        return {
          ...prev,
          reviews: nextReviews,
          weeklyLocks: nextLock
            ? { ...prev.weeklyLocks, [nextLock.weekKey]: nextLock }
            : prev.weeklyLocks,
        };
      });

      if (user && db) {
        const batch = writeBatch(db);
        batch.set(doc(db, 'users', user.uid, 'reviews', review.id), cleanReviewDoc(review));
        if (nextLock) {
          batch.set(
            doc(db, 'users', user.uid, 'weeklyLocks', nextLock.weekKey),
            cleanWeeklyLockDoc(nextLock),
          );
        }
        await batch.commit();
      }
    },
    [user],
  );

  const deleteReview = useCallback(
    async (reviewId: string) => {
      setData((prev) => ({
        ...prev,
        reviews: prev.reviews.filter((r) => r.id !== reviewId),
      }));
      if (user && db) {
        await deleteDoc(doc(db, 'users', user.uid, 'reviews', reviewId));
      }
    },
    [user],
  );

  // ---------- Daily Check-Ins & Structured Reviews ----------
  const saveDailyCheckIn = useCallback(
    async (input: Omit<DailyCheckIn, 'updatedAt'>) => {
      const next: DailyCheckIn = {
        ...input,
        topTarget: input.topTarget.trim().slice(0, 240),
        reflectionNote: input.reflectionNote.trim().slice(0, 1000),
        updatedAt: Date.now(),
      };
      setData((prev) => ({
        ...prev,
        dailyCheckIns: { ...prev.dailyCheckIns, [next.dateKey]: next },
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'dailyCheckIns', next.dateKey),
          cleanDailyCheckInDoc(next),
        );
      }
    },
    [user],
  );

  const saveStructuredReview = useCallback(
    async (input: {
      id?: string;
      kind: 'monthly' | 'quarterly' | 'gate';
      periodKey: string;
      title: string;
      answers: Record<string, string>;
      spendInr?: number | null;
      outcome?: string;
      createdAt?: number;
    }) => {
      const now = Date.now();
      const id = input.id ?? `${input.kind}_${input.periodKey}`;
      const existing = dataRef.current.structuredReviews.find((r) => r.id === id);
      const review: StructuredReview = {
        id,
        kind: input.kind,
        periodKey: input.periodKey,
        title: input.title,
        answers: input.answers,
        spendInr: input.spendInr ?? null,
        outcome: input.outcome,
        createdAt: input.createdAt ?? existing?.createdAt ?? now,
        updatedAt: now,
      };
      setData((prev) => ({
        ...prev,
        structuredReviews: [
          review,
          ...prev.structuredReviews.filter((r) => r.id !== review.id),
        ].sort((a, b) => b.updatedAt - a.updatedAt),
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'structuredReviews', review.id),
          cleanStructuredReviewDoc(review),
        );
      }
    },
    [user],
  );

  // ---------- Career Hub: Network, Finance, Opportunities, Resources ----------
  const saveNetworkContact = useCallback(
    async (
      input: Omit<NetworkContact, 'id' | 'createdAt' | 'updatedAt'> & {
        id?: string;
        createdAt?: number;
      },
    ) => {
      const now = Date.now();
      const id = input.id ?? generateId('net');
      const existing = dataRef.current.networkContacts.find((c) => c.id === id);
      const contact: NetworkContact = {
        id,
        name: input.name.trim().slice(0, 120),
        role: input.role.trim().slice(0, 120),
        howKnown: input.howKnown.trim().slice(0, 160),
        lastContactDate: input.lastContactDate,
        whatSent: input.whatSent.trim().slice(0, 300),
        replyStatus: input.replyStatus,
        nextFollowUpDate: input.nextFollowUpDate,
        notes: input.notes.trim().slice(0, 500),
        createdAt: input.createdAt ?? existing?.createdAt ?? now,
        updatedAt: now,
      };
      setData((prev) => ({
        ...prev,
        networkContacts: [
          contact,
          ...prev.networkContacts.filter((c) => c.id !== contact.id),
        ].sort((a, b) => b.updatedAt - a.updatedAt),
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'networkContacts', contact.id),
          cleanNetworkContactDoc(contact),
        );
      }
    },
    [user],
  );

  const deleteNetworkContact = useCallback(
    async (contactId: string) => {
      setData((prev) => ({
        ...prev,
        networkContacts: prev.networkContacts.filter((c) => c.id !== contactId),
      }));
      if (user && db) {
        await deleteDoc(doc(db, 'users', user.uid, 'networkContacts', contactId));
      }
    },
    [user],
  );

  const saveFinanceEntry = useCallback(
    async (input: {
      id?: string;
      dateKey: string;
      projectTag: ProjectTag;
      description: string;
      amountInr: number;
      type: 'expense' | 'income';
      createdAt?: number;
    }) => {
      const now = Date.now();
      const entry: FinanceEntry = {
        id: input.id ?? generateId('fin'),
        dateKey: input.dateKey,
        projectTag: input.projectTag,
        description: input.description.trim().slice(0, 160),
        amountInr: Math.max(0, Math.round(input.amountInr)),
        type: input.type,
        createdAt: input.createdAt ?? now,
        updatedAt: now,
      };
      setData((prev) => ({
        ...prev,
        financeEntries: [
          entry,
          ...prev.financeEntries.filter((f) => f.id !== entry.id),
        ].sort((a, b) => b.dateKey.localeCompare(a.dateKey) || b.updatedAt - a.updatedAt),
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'financeEntries', entry.id),
          cleanFinanceEntryDoc(entry),
        );
      }
    },
    [user],
  );

  const deleteFinanceEntry = useCallback(
    async (entryId: string) => {
      setData((prev) => ({
        ...prev,
        financeEntries: prev.financeEntries.filter((f) => f.id !== entryId),
      }));
      if (user && db) {
        await deleteDoc(doc(db, 'users', user.uid, 'financeEntries', entryId));
      }
    },
    [user],
  );

  const saveOpportunityStatus = useCallback(
    async (id: string, status: OpportunityStage, notes: string) => {
      const record: OpportunityRecord = {
        id,
        status,
        notes: notes.trim().slice(0, 500),
        updatedAt: Date.now(),
      };
      setData((prev) => ({
        ...prev,
        opportunityRecords: { ...prev.opportunityRecords, [id]: record },
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'opportunityRecords', id),
          cleanOpportunityRecordDoc(record),
        );
      }
    },
    [user],
  );

  const toggleCompletedResource = useCallback(
    async (resourceId: string) => {
      const set = new Set(dataRef.current.completedResourceIds);
      if (set.has(resourceId)) set.delete(resourceId);
      else set.add(resourceId);
      const next = Array.from(set).slice(0, 100);
      setData((prev) => ({ ...prev, completedResourceIds: next }));
      if (user && db) {
        await setDoc(doc(db, 'users', user.uid, 'careerState', 'resources'), {
          completedResourceIds: next,
          updatedAt: Date.now(),
        });
      }
    },
    [user],
  );

  // ---------- Custom Metrics ----------
  const saveCustomMetric = useCallback(
    async (input: {
      id?: string;
      name: string;
      unit: string;
      departmentId: DepartmentId | null;
      value: number;
      createdAt?: number;
    }) => {
      const now = Date.now();
      const metric: CustomMetric = {
        id: input.id ?? generateId('metric'),
        name: input.name.trim().slice(0, 80),
        unit: input.unit.trim().slice(0, 32),
        departmentId: input.departmentId,
        value: Number.isFinite(input.value) ? input.value : 0,
        createdAt: input.createdAt ?? now,
        updatedAt: now,
      };
      setData((prev) => {
        const exists = prev.customMetrics.some((m) => m.id === metric.id);
        const nextMetrics = exists
          ? prev.customMetrics.map((m) => (m.id === metric.id ? metric : m))
          : [...prev.customMetrics, metric];
        return { ...prev, customMetrics: nextMetrics };
      });
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'customMetrics', metric.id),
          cleanMetricDoc(metric),
        );
      }
      return metric;
    },
    [user],
  );

  const adjustCustomMetric = useCallback(
    async (metricId: string, delta: number) => {
      const existing = dataRef.current.customMetrics.find((m) => m.id === metricId);
      if (!existing) return;
      const updated: CustomMetric = {
        ...existing,
        value: Math.round((existing.value + delta) * 100) / 100,
        updatedAt: Date.now(),
      };
      setData((prev) => ({
        ...prev,
        customMetrics: prev.customMetrics.map((m) => (m.id === metricId ? updated : m)),
      }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'customMetrics', updated.id),
          cleanMetricDoc(updated),
        );
      }
    },
    [user],
  );

  const deleteCustomMetric = useCallback(
    async (metricId: string) => {
      setData((prev) => ({
        ...prev,
        customMetrics: prev.customMetrics.filter((m) => m.id !== metricId),
      }));
      if (user && db) {
        await deleteDoc(doc(db, 'users', user.uid, 'customMetrics', metricId));
      }
    },
    [user],
  );

  // ---------- Settings ----------
  const saveSettings = useCallback(
    async (partial: Partial<StudioSettings>) => {
      const current = dataRef.current.settings;
      const next: StudioSettings = {
        weeklyGoalHours: partial.weeklyGoalHours ?? current.weeklyGoalHours,
        departmentTargets: partial.departmentTargets ?? current.departmentTargets,
        hoursCardRange: partial.hoursCardRange ?? current.hoursCardRange ?? 'week',
        updatedAt: Date.now(),
      };
      setData((prev) => ({ ...prev, settings: next }));
      if (user && db) {
        await setDoc(
          doc(db, 'users', user.uid, 'settings', 'preferences'),
          cleanSettingsDoc(next),
        );
      }
    },
    [user],
  );

  // ---------- Backup Export / Import ----------
  const exportBackup = useCallback(() => {
    const payload = buildBackupPayload(dataRef.current);
    const filename = `studio-clock-backup-${toDateKey()}.json`;
    downloadJsonFile(payload, filename);
  }, []);

  const importBackup = useCallback(
    async (payload: StudioBackupPayload, mode: 'merge' | 'replace') => {
      const base = mode === 'replace' ? createEmptySnapshot() : dataRef.current;

      const shiftMap = new Map<string, Shift>();
      for (const s of base.shifts) shiftMap.set(s.id, s);
      for (const s of payload.shifts) shiftMap.set(s.id, s);
      const shifts = Array.from(shiftMap.values()).sort((a, b) => b.endedAt - a.endedAt);

      const weeklyLocks: Record<string, WeeklyLock> = {
        ...base.weeklyLocks,
        ...payload.weeklyLocks,
      };

      const reviewMap = new Map<string, WeeklyReview>();
      for (const r of base.reviews) reviewMap.set(r.id, r);
      for (const r of payload.reviews) reviewMap.set(r.id, r);
      const reviews = Array.from(reviewMap.values()).sort(
        (a, b) => b.weekKey.localeCompare(a.weekKey) || b.updatedAt - a.updatedAt,
      );

      const metricMap = new Map<string, CustomMetric>();
      for (const m of base.customMetrics) metricMap.set(m.id, m);
      for (const m of payload.customMetrics) metricMap.set(m.id, m);
      const customMetrics = Array.from(metricMap.values()).sort(
        (a, b) => a.createdAt - b.createdAt,
      );

      const roadmapProgress = { ...base.roadmapProgress, ...payload.roadmapProgress };
      const dailyCheckIns = { ...base.dailyCheckIns, ...payload.dailyCheckIns };

      const structMap = new Map<string, StructuredReview>();
      for (const r of base.structuredReviews) structMap.set(r.id, r);
      for (const r of payload.structuredReviews) structMap.set(r.id, r);
      const structuredReviews = Array.from(structMap.values()).sort(
        (a, b) => b.updatedAt - a.updatedAt,
      );

      const contactMap = new Map<string, NetworkContact>();
      for (const c of base.networkContacts) contactMap.set(c.id, c);
      for (const c of payload.networkContacts) contactMap.set(c.id, c);
      const networkContacts = Array.from(contactMap.values()).sort(
        (a, b) => b.updatedAt - a.updatedAt,
      );

      const financeMap = new Map<string, FinanceEntry>();
      for (const f of base.financeEntries) financeMap.set(f.id, f);
      for (const f of payload.financeEntries) financeMap.set(f.id, f);
      const financeEntries = Array.from(financeMap.values()).sort(
        (a, b) => b.dateKey.localeCompare(a.dateKey) || b.updatedAt - a.updatedAt,
      );

      const opportunityRecords = { ...base.opportunityRecords, ...payload.opportunityRecords };
      const completedResourceIds = Array.from(
        new Set([...base.completedResourceIds, ...payload.completedResourceIds]),
      ).slice(0, 100);

      const settings =
        mode === 'replace' || payload.settings.updatedAt >= base.settings.updatedAt
          ? payload.settings
          : base.settings;

      const activeShift =
        mode === 'replace' ? payload.activeShift : (base.activeShift ?? payload.activeShift);

      const merged: StudioDataSnapshot = {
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

      setData(merged);

      if (user && db) {
        const uid = user.uid;
        const ops: Array<(batch: ReturnType<typeof writeBatch>) => void> = [];

        if (mode === 'replace') {
          for (const old of dataRef.current.shifts) {
            if (!shiftMap.has(old.id)) ops.push((b) => b.delete(doc(db!, 'users', uid, 'shifts', old.id)));
          }
          for (const wk of Object.keys(dataRef.current.weeklyLocks)) {
            if (!(wk in weeklyLocks)) ops.push((b) => b.delete(doc(db!, 'users', uid, 'weeklyLocks', wk)));
          }
          for (const old of dataRef.current.reviews) {
            if (!reviewMap.has(old.id)) ops.push((b) => b.delete(doc(db!, 'users', uid, 'reviews', old.id)));
          }
          for (const old of dataRef.current.customMetrics) {
            if (!metricMap.has(old.id)) ops.push((b) => b.delete(doc(db!, 'users', uid, 'customMetrics', old.id)));
          }
        }

        for (const s of merged.shifts) {
          ops.push((b) => b.set(doc(db!, 'users', uid, 'shifts', s.id), cleanShiftDoc(s)));
        }
        for (const lock of Object.values(merged.weeklyLocks)) {
          ops.push((b) =>
            b.set(doc(db!, 'users', uid, 'weeklyLocks', lock.weekKey), cleanWeeklyLockDoc(lock)),
          );
        }
        for (const r of merged.reviews) {
          ops.push((b) => b.set(doc(db!, 'users', uid, 'reviews', r.id), cleanReviewDoc(r)));
        }
        for (const m of merged.customMetrics) {
          ops.push((b) =>
            b.set(doc(db!, 'users', uid, 'customMetrics', m.id), cleanMetricDoc(m)),
          );
        }
        for (const p of Object.values(merged.roadmapProgress)) {
          ops.push((b) =>
            b.set(
              doc(db!, 'users', uid, 'roadmapProgress', p.weekKey),
              cleanRoadmapProgressDoc(p),
            ),
          );
        }
        for (const c of Object.values(merged.dailyCheckIns)) {
          ops.push((b) =>
            b.set(doc(db!, 'users', uid, 'dailyCheckIns', c.dateKey), cleanDailyCheckInDoc(c)),
          );
        }
        for (const r of merged.structuredReviews) {
          ops.push((b) =>
            b.set(
              doc(db!, 'users', uid, 'structuredReviews', r.id),
              cleanStructuredReviewDoc(r),
            ),
          );
        }
        for (const c of merged.networkContacts) {
          ops.push((b) =>
            b.set(doc(db!, 'users', uid, 'networkContacts', c.id), cleanNetworkContactDoc(c)),
          );
        }
        for (const f of merged.financeEntries) {
          ops.push((b) =>
            b.set(doc(db!, 'users', uid, 'financeEntries', f.id), cleanFinanceEntryDoc(f)),
          );
        }
        for (const o of Object.values(merged.opportunityRecords)) {
          ops.push((b) =>
            b.set(
              doc(db!, 'users', uid, 'opportunityRecords', o.id),
              cleanOpportunityRecordDoc(o),
            ),
          );
        }
        ops.push((b) =>
          b.set(doc(db!, 'users', uid, 'careerState', 'resources'), {
            completedResourceIds: merged.completedResourceIds,
            updatedAt: Date.now(),
          }),
        );
        ops.push((b) =>
          b.set(doc(db!, 'users', uid, 'settings', 'preferences'), cleanSettingsDoc(merged.settings)),
        );
        if (merged.activeShift) {
          ops.push((b) =>
            b.set(
              doc(db!, 'users', uid, 'activeShift', 'current'),
              cleanActiveShiftDoc(merged.activeShift!),
            ),
          );
        } else if (mode === 'replace') {
          ops.push((b) => b.delete(doc(db!, 'users', uid, 'activeShift', 'current')));
        }

        await commitBatchedWrites(db, ops);
      }
    },
    [user],
  );

  const importLocalDataToCloud = useCallback(async () => {
    const localSnap = loadLocalSnapshot();
    await importBackup(buildBackupPayload(localSnap), 'merge');
    saveLocalSnapshot(createEmptySnapshot());
    setLocalDraftCount(0);
  }, [importBackup]);

  return {
    user,
    authReady,
    authError,
    isFirebaseConfigured,
    localMode,
    syncStatus,
    isOnline,
    localDraftCount,
    data,
    handleSignIn,
    continueLocally,
    handleSignOut,
    setWeekTier,
    setWeekLoadOverride,
    toggleRoadmapTask,
    skipRoadmapTask,
    collapseWeekToFallback,
    saveWeekGateOutcome,
    startShift,
    togglePauseShift,
    discardActiveShift,
    completeActiveShift,
    saveShift,
    deleteShift,
    saveWeeklyLock,
    toggleWeeklyLockShipped,
    saveReview,
    deleteReview,
    saveDailyCheckIn,
    saveStructuredReview,
    saveNetworkContact,
    deleteNetworkContact,
    saveFinanceEntry,
    deleteFinanceEntry,
    saveOpportunityStatus,
    toggleCompletedResource,
    saveCustomMetric,
    adjustCustomMetric,
    deleteCustomMetric,
    saveSettings,
    exportBackup,
    importBackup,
    importLocalDataToCloud,
  };
}
