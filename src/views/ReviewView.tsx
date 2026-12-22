import { useEffect, useState, type FormEvent } from 'react';
import { Trash2 } from 'lucide-react';
import { formatWeekLabel, getMondayWeekKey, getNextWeekKey } from '../lib/date';
import type { WeeklyReview } from '../types';

interface ReviewViewProps {
  reviews: WeeklyReview[];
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
}

export function ReviewView({
  reviews,
  nowMs,
  onSaveReview,
  onDeleteReview,
}: ReviewViewProps) {
  const currentWeekKey = getMondayWeekKey(nowMs);
  const existingCurrent = reviews.find((r) => r.weekKey === currentWeekKey);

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
        createdAt: reviews.find((r) => r.id === (editingId ?? weekKey))?.createdAt,
      });
      setSavedMsg(
        syncNextLock && nextFridayLock.trim()
          ? `Saved · Next Friday Lock set for ${formatWeekLabel(getNextWeekKey(weekKey))}`
          : 'Sunday Review saved.',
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
      {/* 3-question composer */}
      <section className="bento-card p-5 sm:p-6">
        <div className="mb-5 flex flex-wrap items-start justify-between gap-3">
          <div>
            <h2 className="text-[19px] font-bold tracking-tight text-white">
              Sunday Review
            </h2>
            <p className="mt-0.5 text-[13px] text-[#8E8E93]">
              Week of {formatWeekLabel(weekKey)}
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
            <label
              htmlFor="review-shipped"
              className="mb-1.5 block text-[13px] font-semibold text-white"
            >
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
            <label
              htmlFor="review-stalled"
              className="mb-1.5 block text-[13px] font-semibold text-white"
            >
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
            <label
              htmlFor="review-next-lock"
              className="mb-1.5 block text-[13px] font-semibold text-white"
            >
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

      {/* Chronological Archive */}
      <section className="space-y-3">
        <div className="flex items-center justify-between px-1">
          <h3 className="text-[14px] font-semibold uppercase tracking-[0.06em] text-[#8E8E93]">
            Archive
          </h3>
          <span className="tabular-nums text-[12px] text-[#6E6E73]">
            {reviews.length} {reviews.length === 1 ? 'entry' : 'entries'}
          </span>
        </div>

        {reviews.length === 0 ? (
          <div className="bento-card px-5 py-10 text-center">
            <p className="text-[14px] font-medium text-[#AEAEB2]">No reviews archived yet</p>
            <p className="mt-1 text-[12.5px] text-[#6E6E73]">
              Save your first Sunday reflection above to build a weekly log.
            </p>
          </div>
        ) : (
          <div className="space-y-3">
            {reviews.map((review) => (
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
                      {confirmDeleteId === review.id ? 'Confirm' : ''}
                    </button>
                  </div>
                </div>

                <dl className="mt-3 space-y-3 text-[13.5px]">
                  {review.shipped && (
                    <div>
                      <dt className="text-[11.5px] font-medium uppercase tracking-[0.06em] text-[#6E6E73]">
                        What shipped
                      </dt>
                      <dd className="mt-0.5 whitespace-pre-wrap leading-relaxed text-[#E5E5EA]">
                        {review.shipped}
                      </dd>
                    </div>
                  )}
                  {review.stalled && (
                    <div>
                      <dt className="text-[11.5px] font-medium uppercase tracking-[0.06em] text-[#6E6E73]">
                        Where I stalled
                      </dt>
                      <dd className="mt-0.5 whitespace-pre-wrap leading-relaxed text-[#AEAEB2]">
                        {review.stalled}
                      </dd>
                    </div>
                  )}
                  {review.nextFridayLock && (
                    <div>
                      <dt className="text-[11.5px] font-medium uppercase tracking-[0.06em] text-[#6E6E73]">
                        Next Friday Lock
                      </dt>
                      <dd className="mt-0.5 font-medium text-white">
                        {review.nextFridayLock}
                      </dd>
                    </div>
                  )}
                </dl>
              </article>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
