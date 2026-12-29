import { useEffect, useState, type FormEvent } from 'react';
import { AlertTriangle, Check, Trash2 } from 'lucide-react';
import { MONTHLY_BUDGET_CAP_INR, MONTHLY_REVIEW_QUESTIONS } from '../constants';
import { formatHoursNumber, formatWeekLabel, getMondayWeekKey, getNextWeekKey, toDateKey } from '../lib/date';
import {
  getCurrentRoadmapWeek,
  getDueReviews,
  getTodaysTaskQueue,
  summarizeMonthFinance,
} from '../lib/roadmapEngine';
import { filterShiftsByRange, sumDurationMs } from '../lib/stats';
import type {
  DailyCheckIn,
  StudioDataSnapshot,
  WeeklyReview,
} from '../types';

interface ReviewViewProps {
  data: StudioDataSnapshot;
  nowMs: number;
  onSaveReview: (input: {
    id?: string;
    weekKey: string;
    shipped: string;
    stalled: string;
    nextFridayLock: string;
    syncNextLock?: boolean;
    createdAt?: number;
  }) => Promise<void> | void;
  onDeleteReview: (reviewId: string) => Promise<void> | void;
  onSaveDailyCheckIn: (input: Omit<DailyCheckIn, 'updatedAt'>) => Promise<void> | void;
  onSaveStructuredReview: (input: {
    id?: string;
    kind: 'monthly' | 'quarterly' | 'gate';
    periodKey: string;
    title: string;
    answers: Record<string, string>;
    spendInr?: number | null;
    outcome?: string;
  }) => Promise<void> | void;
  onSaveGateOutcome: (
    weekKey: string,
    outcome: 'passed' | 'failed' | 'deferred',
    evidencePath?: string,
  ) => Promise<void> | void;
}

export function ReviewView({
  data,
  nowMs,
  onSaveReview,
  onDeleteReview,
  onSaveDailyCheckIn,
  onSaveStructuredReview,
  onSaveGateOutcome,
}: ReviewViewProps) {
  const currentWeekKey = getMondayWeekKey(nowMs);
  const todayKey = toDateKey(nowMs);
  const { week: roadmapWeek } = getCurrentRoadmapWeek(nowMs);
  const weekProgress = data.roadmapProgress[roadmapWeek.weekKey];
  const queue = getTodaysTaskQueue(roadmapWeek, weekProgress, nowMs);
  const due = getDueReviews(
    roadmapWeek,
    weekProgress,
    data.dailyCheckIns,
    data.reviews,
    data.structuredReviews,
    nowMs,
  );
  const monthFinance = summarizeMonthFinance(data.financeEntries, due.monthKey);
  const weekHoursLogged = formatHoursNumber(
    sumDurationMs(filterShiftsByRange(data.shifts, 'week', nowMs)),
  );

  // Daily Review state
  const existingDaily = data.dailyCheckIns[todayKey];
  const [dailyTarget, setDailyTarget] = useState(
    () => existingDaily?.topTarget ?? queue.primaryTask?.task.title ?? roadmapWeek.objective,
  );
  const [dailyCompleted, setDailyCompleted] = useState(existingDaily?.completed ?? false);
  const [dailyEnergy, setDailyEnergy] = useState<DailyCheckIn['energy']>(
    existingDaily?.energy ?? 'good',
  );
  const [dailyReflection, setDailyReflection] = useState(existingDaily?.reflectionNote ?? '');
  const [dailySavedMsg, setDailySavedMsg] = useState<string | null>(null);

  // Decision Gate state
  const [gateOutcome, setGateOutcome] = useState<'passed' | 'failed' | 'deferred'>(
    weekProgress?.gateOutcome ?? 'passed',
  );
  const [gateEvidence, setGateEvidence] = useState(weekProgress?.evidencePath ?? '');
  const [gateSavedMsg, setGateSavedMsg] = useState<string | null>(null);

  // Monthly 9-Q Review state
  const existingMonthly = data.structuredReviews.find(
    (r) => r.kind === 'monthly' && r.periodKey === due.monthKey,
  );
  const [showMonthly, setShowMonthly] = useState(due.monthlyRequired);
  const [monthlyAnswers, setMonthlyAnswers] = useState<Record<string, string>>(
    () => existingMonthly?.answers ?? {},
  );
  const [monthlySavedMsg, setMonthlySavedMsg] = useState<string | null>(null);

  // Quarterly Scorecard state
  const existingQuarterly = data.structuredReviews.find(
    (r) => r.kind === 'quarterly' && r.periodKey === roadmapWeek.quarter,
  );
  const [showQuarterly, setShowQuarterly] = useState(due.quarterlyRequired);
  const [qPortfolio, setQPortfolio] = useState(existingQuarterly?.answers?.portfolio ?? '');
  const [qWriting, setQWriting] = useState(existingQuarterly?.answers?.writing ?? '');
  const [qDirecting, setQDirecting] = useState(existingQuarterly?.answers?.directing ?? '');
  const [qSustainability, setQSustainability] = useState(
    existingQuarterly?.answers?.sustainability ?? '',
  );
  const [qSavedMsg, setQSavedMsg] = useState<string | null>(null);

  // Weekly Sunday Review state
  const existingCurrent = data.reviews.find((r) => r.weekKey === currentWeekKey);
  const [editingId, setEditingId] = useState<string | null>(existingCurrent?.id ?? null);
  const [weekKey, setWeekKey] = useState(currentWeekKey);
  const [shipped, setShipped] = useState(existingCurrent?.shipped ?? '');
  const [stalled, setStalled] = useState(existingCurrent?.stalled ?? '');
  const [nextFridayLock, setNextFridayLock] = useState(
    existingCurrent?.nextFridayLock ?? '',
  );
  const [syncNextLock, setSyncNextLock] = useState(true);
  const [saving, setSaving] = useState(false);
  const [savedMsg, setSavedMsg] = useState<string | null>(null);
  const [confirmDeleteId, setConfirmDeleteId] = useState<string | null>(null);

  useEffect(() => {
    if (!editingId && existingCurrent && weekKey === currentWeekKey) {
      setEditingId(existingCurrent.id);
      setShipped(existingCurrent.shipped);
      setStalled(existingCurrent.stalled);
      setNextFridayLock(existingCurrent.nextFridayLock);
    }
  }, [existingCurrent, editingId, weekKey, currentWeekKey]);

  const handleDailySubmit = async (e: FormEvent) => {
    e.preventDefault();
    await onSaveDailyCheckIn({
      dateKey: todayKey,
      topTarget: dailyTarget,
      completed: dailyCompleted,
      reflectionNote: dailyReflection,
      energy: dailyEnergy,
    });
    setDailySavedMsg('Daily review saved.');
  };

  const handleGateSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!roadmapWeek.gate) return;
    await onSaveGateOutcome(roadmapWeek.weekKey, gateOutcome, gateEvidence);
    await onSaveStructuredReview({
      kind: 'gate',
      periodKey: roadmapWeek.gate.id,
      title: roadmapWeek.gate.title,
      answers: {
        passCriteria: roadmapWeek.gate.passCriteria,
        evidence: gateEvidence,
      },
      outcome: gateOutcome,
    });
    setGateSavedMsg(`Gate marked "${gateOutcome}".`);
  };

  const handleMonthlySubmit = async (e: FormEvent) => {
    e.preventDefault();
    await onSaveStructuredReview({
      kind: 'monthly',
      periodKey: due.monthKey,
      title: `Monthly Review · ${due.monthKey}`,
      answers: monthlyAnswers,
      spendInr: monthFinance.expenseInr,
    });
    setMonthlySavedMsg(`Monthly 9-point audit saved for ${due.monthKey}.`);
  };

  const handleQuarterlySubmit = async (e: FormEvent) => {
    e.preventDefault();
    await onSaveStructuredReview({
      kind: 'quarterly',
      periodKey: roadmapWeek.quarter,
      title: `${roadmapWeek.quarter} Scorecard`,
      answers: {
        milestone: roadmapWeek.quarterMilestone,
        portfolio: qPortfolio,
        writing: qWriting,
        directing: qDirecting,
        sustainability: qSustainability,
      },
    });
    setQSavedMsg(`${roadmapWeek.quarter} Scorecard saved.`);
  };

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (saving || (!shipped.trim() && !stalled.trim() && !nextFridayLock.trim())) return;
    setSaving(true);
    setSavedMsg(null);
    try {
      await onSaveReview({
        id: editingId ?? weekKey,
        weekKey,
        shipped,
        stalled,
        nextFridayLock,
        syncNextLock,
        createdAt: data.reviews.find((r) => r.id === (editingId ?? weekKey))?.createdAt,
      });
      setSavedMsg(
        syncNextLock && nextFridayLock.trim()
          ? `Saved · Next Friday Lock set for ${formatWeekLabel(getNextWeekKey(weekKey))}`
          : 'Weekly Review saved.',
      );
    } finally {
      setSaving(false);
    }
  };

  const loadForEdit = (review: WeeklyReview) => {
    setEditingId(review.id);
    setWeekKey(review.weekKey);
    setShipped(review.shipped);
    setStalled(review.stalled);
    setNextFridayLock(review.nextFridayLock);
    setSavedMsg(null);
    window.scrollTo({ top: 0, behavior: 'smooth' });
  };

  return (
    <div className="space-y-5">
      {/* Status Banner showing triggered reviews */}
      <div className="bento-card flex flex-wrap items-center justify-between gap-2.5 px-5 py-3.5 text-[12.5px]">
        <div className="flex flex-wrap items-center gap-2">
          <span className="font-semibold text-white">
            {roadmapWeek.weekNumber === 0 ? 'Preflight' : `W${String(roadmapWeek.weekNumber).padStart(2, '0')}`} · {roadmapWeek.quarter}
          </span>
          <span className="text-[#6E6E73]">·</span>
          <span className="text-[#AEAEB2]">
            {weekHoursLogged}h / {queue.targetHours}h ({queue.tier})
          </span>
          <span className="text-[#6E6E73]">·</span>
          <span className="text-[#AEAEB2]">
            ₹{monthFinance.expenseInr}/₹{MONTHLY_BUDGET_CAP_INR} mo
          </span>
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setShowMonthly((v) => !v)}
            className="oled-btn-ghost py-1 text-[12px]"
          >
            {showMonthly ? 'Hide' : 'Open'} Monthly 9-Q
          </button>
          <button
            type="button"
            onClick={() => setShowQuarterly((v) => !v)}
            className="oled-btn-ghost py-1 text-[12px]"
          >
            {showQuarterly ? 'Hide' : 'Open'} {roadmapWeek.quarter} Scorecard
          </button>
        </div>
      </div>

      {/* 1. DAILY TARGET & WRAP-UP REVIEW */}
      <section className="bento-card p-5 sm:p-6">
        <div className="mb-4 flex items-start justify-between gap-3">
          <div>
            <h2 className="text-[18px] font-bold tracking-tight text-white">
              Daily Review ({todayKey})
            </h2>
            <p className="mt-0.5 text-[12.5px] text-[#8E8E93]">
              Reflection prompt: {roadmapWeek.reflectionPrompt}
            </p>
          </div>
          {existingDaily && (
            <span className="inline-flex items-center gap-1 rounded-full bg-white/[0.1] px-2.5 py-0.5 text-[11px] font-semibold text-white">
              <Check className="h-3 w-3" />
              Logged
            </span>
          )}
        </div>

        <form onSubmit={handleDailySubmit} className="space-y-3.5">
          <div>
            <label htmlFor="daily-target" className="mb-1 block text-[12px] font-semibold text-white">
              Today&apos;s Priority Target
            </label>
            <input
              id="daily-target"
              type="text"
              maxLength={240}
              value={dailyTarget}
              onChange={(e) => setDailyTarget(e.target.value)}
              className="oled-input text-[14px]"
            />
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3">
            <label className="flex cursor-pointer items-center gap-2 text-[13px] font-medium text-white">
              <input
                type="checkbox"
                checked={dailyCompleted}
                onChange={(e) => setDailyCompleted(e.target.checked)}
                className="h-4 w-4 accent-white"
              />
              Completed today&apos;s target
            </label>

            <div className="flex items-center gap-1.5">
              <span className="text-[12px] text-[#8E8E93]">Load & sleep check:</span>
              {(['good', 'tight', 'drained'] as const).map((level) => (
                <button
                  key={level}
                  type="button"
                  onClick={() => setDailyEnergy(level)}
                  className={`rounded-full px-2.5 py-1 text-[11.5px] font-semibold capitalize transition-colors ${
                    dailyEnergy === level
                      ? 'bg-white text-[#060608]'
                      : 'border border-white/[0.08] text-[#8E8E93] hover:text-white'
                  }`}
                >
                  {level}
                </button>
              ))}
            </div>
          </div>

          <textarea
            rows={2}
            maxLength={1000}
            value={dailyReflection}
            onChange={(e) => setDailyReflection(e.target.value)}
            placeholder="1–2 lines answering today's craft reflection or blocker…"
            className="oled-input resize-none text-[13.5px]"
          />

          <div className="flex items-center justify-between gap-3">
            <span className="text-[12px] text-[#D1D1D6]">{dailySavedMsg ?? ''}</span>
            <button type="submit" className="oled-btn-primary text-[13px]">
              Save Daily Review
            </button>
          </div>
        </form>
      </section>

      {/* 2. DECISION GATE (when active this week) */}
      {roadmapWeek.gate && (
        <section className="bento-card border-white/20 p-5 sm:p-6">
          <div className="mb-3 flex items-center gap-2">
            <AlertTriangle className="h-5 w-5 text-white" />
            <h2 className="text-[18px] font-bold text-white">
              {roadmapWeek.gate.title} ({roadmapWeek.gate.date})
            </h2>
          </div>
          <p className="text-[13px] text-[#D1D1D6]">
            <strong>Pass requires:</strong> {roadmapWeek.gate.passCriteria}
          </p>
          <p className="mt-1 text-[12.5px] text-[#8E8E93]">
            <strong>If it fails:</strong> {roadmapWeek.gate.failAction}
          </p>

          <form onSubmit={handleGateSubmit} className="mt-4 space-y-3">
            <div className="grid grid-cols-3 gap-2">
              {(['passed', 'failed', 'deferred'] as const).map((status) => (
                <button
                  key={status}
                  type="button"
                  onClick={() => setGateOutcome(status)}
                  className={`rounded-xl py-2 text-[13px] font-semibold capitalize transition-colors ${
                    gateOutcome === status
                      ? 'bg-white text-[#060608]'
                      : 'border border-white/[0.08] bg-[#121216] text-[#8E8E93] hover:text-white'
                  }`}
                >
                  {status}
                </button>
              ))}
            </div>
            <input
              type="text"
              maxLength={300}
              value={gateEvidence}
              onChange={(e) => setGateEvidence(e.target.value)}
              placeholder="Evidence link / decision note (e.g., signed memo, cold viewer score 4/5)…"
              className="oled-input text-[13.5px]"
            />
            <div className="flex items-center justify-between gap-2">
              <span className="text-[12px] text-[#D1D1D6]">{gateSavedMsg ?? ''}</span>
              <button type="submit" className="oled-btn-primary text-[13px]">
                Sign Gate Decision
              </button>
            </div>
          </form>
        </section>
      )}

      {/* 3. MONTHLY 9-QUESTION REVIEW (when month-end or opened) */}
      {showMonthly && (
        <section className="bento-card p-5 sm:p-6">
          <div className="mb-4">
            <h2 className="text-[18px] font-bold text-white">
              Month-End Audit ({due.monthKey})
            </h2>
            <p className="mt-0.5 text-[12.5px] text-[#8E8E93]">
              9-question review demanded by the markdown · Logged spend: ₹{monthFinance.expenseInr} / ₹{MONTHLY_BUDGET_CAP_INR}
            </p>
            {roadmapWeek.networkingTarget && (
              <p className="mt-1 text-[12.5px] text-[#D1D1D6]">
                <strong>Monthly Networking Target:</strong> {roadmapWeek.networkingTarget}
              </p>
            )}
          </div>

          <form onSubmit={handleMonthlySubmit} className="space-y-3">
            {MONTHLY_REVIEW_QUESTIONS.map((q) => (
              <div key={q.id}>
                <label className="mb-1 block text-[12px] font-semibold text-white">
                  {q.label}
                </label>
                <input
                  type="text"
                  maxLength={1500}
                  value={monthlyAnswers[q.id] ?? ''}
                  onChange={(e) =>
                    setMonthlyAnswers((prev) => ({ ...prev, [q.id]: e.target.value }))
                  }
                  className="oled-input text-[13px]"
                />
              </div>
            ))}
            <div className="flex items-center justify-between pt-1">
              <span className="text-[12px] text-[#D1D1D6]">{monthlySavedMsg ?? ''}</span>
              <button type="submit" className="oled-btn-primary text-[13px]">
                Save Monthly Audit
              </button>
            </div>
          </form>
        </section>
      )}

      {/* 4. QUARTERLY SCORECARD */}
      {showQuarterly && (
        <section className="bento-card p-5 sm:p-6">
          <h2 className="text-[18px] font-bold text-white">
            {roadmapWeek.quarter} Scorecard & Go/No-Go
          </h2>
          <p className="mt-0.5 text-[12.5px] text-[#8E8E93]">
            Target milestone: {roadmapWeek.quarterMilestone}
          </p>
          <form onSubmit={handleQuarterlySubmit} className="mt-4 space-y-3">
            <input
              type="text"
              placeholder="Portfolio evidence gained"
              value={qPortfolio}
              onChange={(e) => setQPortfolio(e.target.value)}
              className="oled-input text-[13px]"
            />
            <input
              type="text"
              placeholder="Writing evidence (scripts locked, pages drafted)"
              value={qWriting}
              onChange={(e) => setQWriting(e.target.value)}
              className="oled-input text-[13px]"
            />
            <input
              type="text"
              placeholder="Directing / Production evidence"
              value={qDirecting}
              onChange={(e) => setQDirecting(e.target.value)}
              className="oled-input text-[13px]"
            />
            <input
              type="text"
              placeholder="CSE grades, sleep, rest days & MOSAIC check"
              value={qSustainability}
              onChange={(e) => setQSustainability(e.target.value)}
              className="oled-input text-[13px]"
            />
            <div className="flex items-center justify-between">
              <span className="text-[12px] text-[#D1D1D6]">{qSavedMsg ?? ''}</span>
              <button type="submit" className="oled-btn-primary text-[13px]">
                Save {roadmapWeek.quarter} Scorecard
              </button>
            </div>
          </form>
        </section>
      )}

      {/* 5. WEEKLY SUNDAY REVIEW */}
      <section className="bento-card p-5 sm:p-6">
        <div className="mb-4 flex flex-wrap items-start justify-between gap-3">
          <div>
            <h2 className="text-[19px] font-bold tracking-tight text-white">
              Weekly Sunday Review
            </h2>
            <p className="mt-0.5 text-[13px] text-[#8E8E93]">
              Week of {formatWeekLabel(weekKey)} · Roadmap deliverable: {roadmapWeek.deliverable}
            </p>
            <p className="mt-0.5 text-[12px] text-[#6E6E73]">
              Done test: {roadmapWeek.doneWhen}
            </p>
          </div>
          {weekKey !== currentWeekKey && (
            <button
              type="button"
              onClick={() => {
                setEditingId(existingCurrent?.id ?? null);
                setWeekKey(currentWeekKey);
                setShipped(existingCurrent?.shipped ?? '');
                setStalled(existingCurrent?.stalled ?? '');
                setNextFridayLock(existingCurrent?.nextFridayLock ?? '');
                setSavedMsg(null);
              }}
              className="oled-btn-ghost text-[12.5px]"
            >
              Back to this week
            </button>
          )}
        </div>

        <form onSubmit={handleSubmit} className="space-y-4">
          <div>
            <label htmlFor="review-shipped" className="mb-1.5 block text-[13px] font-semibold text-white">
              1. What shipped?
            </label>
            <textarea
              id="review-shipped"
              rows={3}
              maxLength={2000}
              value={shipped}
              onChange={(e) => setShipped(e.target.value)}
              placeholder="Pages locked, reels cut, auditions submitted, concrete wins…"
              className="oled-input resize-none"
            />
          </div>

          <div>
            <label htmlFor="review-stalled" className="mb-1.5 block text-[13px] font-semibold text-white">
              2. Where did I stall?
            </label>
            <textarea
              id="review-stalled"
              rows={3}
              maxLength={2000}
              value={stalled}
              onChange={(e) => setStalled(e.target.value)}
              placeholder="Friction points, avoidance loops, over-scoping…"
              className="oled-input resize-none"
            />
          </div>

          <div>
            <label htmlFor="review-next-lock" className="mb-1.5 block text-[13px] font-semibold text-white">
              3. Next week&apos;s Friday Lock
            </label>
            <input
              id="review-next-lock"
              type="text"
              maxLength={240}
              value={nextFridayLock}
              onChange={(e) => setNextFridayLock(e.target.value)}
              placeholder="One crisp deliverable due next Friday"
              className="oled-input"
            />
            <label className="mt-2.5 flex cursor-pointer items-center gap-2 text-[12.5px] text-[#8E8E93]">
              <input
                type="checkbox"
                checked={syncNextLock}
                onChange={(e) => setSyncNextLock(e.target.checked)}
                className="h-4 w-4 rounded border-white/20 bg-[#111114] accent-white"
              />
              Automatically pin this as next week&apos;s Friday Lock card
            </label>
          </div>

          <div className="flex flex-wrap items-center justify-between gap-3 pt-1">
            {savedMsg ? (
              <span className="text-[12.5px] text-[#D1D1D6]" role="status">
                {savedMsg}
              </span>
            ) : (
              <span />
            )}

            <button
              type="submit"
              disabled={
                saving || (!shipped.trim() && !stalled.trim() && !nextFridayLock.trim())
              }
              className="oled-btn-primary"
            >
              {saving ? 'Saving…' : existingCurrent && weekKey === currentWeekKey ? 'Update Review' : 'Save Review'}
            </button>
          </div>
        </form>
      </section>

      {/* Archive */}
      <section className="space-y-3">
        <div className="flex items-center justify-between px-1">
          <h3 className="text-[14px] font-semibold uppercase tracking-[0.06em] text-[#8E8E93]">
            Review Archive
          </h3>
          <span className="tabular-nums text-[12px] text-[#6E6E73]">
            {data.reviews.length + data.structuredReviews.length} entries
          </span>
        </div>

        {data.structuredReviews.map((sr) => (
          <article key={sr.id} className="bento-card p-5">
            <div className="flex items-center justify-between gap-2">
              <h4 className="text-[15px] font-semibold text-white">{sr.title}</h4>
              <span className="rounded-md bg-white/[0.08] px-2 py-0.5 text-[10.5px] font-semibold uppercase text-white">
                {sr.kind}{sr.outcome ? ` · ${sr.outcome}` : ''}
              </span>
            </div>
            <div className="mt-2 space-y-1 text-[12.5px] text-[#AEAEB2]">
              {Object.entries(sr.answers)
                .filter(([, v]) => v.trim())
                .map(([k, v]) => (
                  <p key={k}>
                    <span className="text-[#6E6E73]">{k}: </span>
                    {v}
                  </p>
                ))}
            </div>
          </article>
        ))}

        {data.reviews.length === 0 && data.structuredReviews.length === 0 ? (
          <div className="bento-card px-5 py-10 text-center">
            <p className="text-[14px] font-medium text-[#AEAEB2]">No reviews archived yet</p>
            <p className="mt-1 text-[12.5px] text-[#6E6E73]">
              Save your daily, weekly, monthly, or gate reviews above to build your career log.
            </p>
          </div>
        ) : (
          <div className="space-y-3">
            {data.reviews.map((review) => (
              <article key={review.id} className="bento-card p-5">
                <div className="flex items-center justify-between gap-3">
                  <h4 className="text-[15.5px] font-semibold text-white">
                    Week of {formatWeekLabel(review.weekKey)}
                  </h4>
                  <div className="flex items-center gap-1">
                    <button
                      type="button"
                      onClick={() => loadForEdit(review)}
                      className="oled-btn-ghost py-1 text-[12px]"
                    >
                      Edit
                    </button>
                    <button
                      type="button"
                      onClick={async () => {
                        if (confirmDeleteId !== review.id) {
                          setConfirmDeleteId(review.id);
                          return;
                        }
                        await onDeleteReview(review.id);
                        setConfirmDeleteId(null);
                      }}
                      aria-label={`Delete review for week of ${formatWeekLabel(review.weekKey)}`}
                      className="oled-btn-ghost py-1 text-[12px]"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                      {confirmDeleteId === review.id ? 'Confirm' : 'Delete'}
                    </button>
                  </div>
                </div>

                <div className="mt-3 space-y-2.5 text-[13.5px]">
                  {review.shipped && (
                    <div>
                      <span className="text-[11.5px] font-semibold uppercase tracking-[0.06em] text-[#8E8E93]">
                        Shipped
                      </span>
                      <p className="mt-0.5 whitespace-pre-line text-[#E5E5EA]">{review.shipped}</p>
                    </div>
                  )}
                  {review.stalled && (
                    <div>
                      <span className="text-[11.5px] font-semibold uppercase tracking-[0.06em] text-[#8E8E93]">
                        Stalled
                      </span>
                      <p className="mt-0.5 whitespace-pre-line text-[#AEAEB2]">{review.stalled}</p>
                    </div>
                  )}
                  {review.nextFridayLock && (
                    <div>
                      <span className="text-[11.5px] font-semibold uppercase tracking-[0.06em] text-[#8E8E93]">
                        Next Friday Lock
                      </span>
                      <p className="mt-0.5 font-medium text-white">{review.nextFridayLock}</p>
                    </div>
                  )}
                </div>
              </article>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
