import { useEffect, useState, type FormEvent } from 'react';
import { DEPARTMENT_MAP } from '../constants';
import { ROADMAP_TASK_LOOKUP } from '../data/roadmap';
import { formatElapsedClock } from '../lib/date';
import { getElapsedMs } from '../lib/stats';
import type { ActiveShift, CustomMetric, ShiftOutcome } from '../types';
import { Modal } from './Modal';

interface WrapUpModalProps {
  open: boolean;
  shift: ActiveShift | null;
  nowMs: number;
  customMetrics: CustomMetric[];
  onClose: () => void;
  onSave: (input: {
    outcome: ShiftOutcome;
    wrapNote: string;
    outputMetricId: string | null;
    outputValue: number | null;
    endedAt: number;
  }) => Promise<void> | void;
  onDiscard: () => Promise<void> | void;
}

const OUTCOMES: Array<{ id: ShiftOutcome; label: string }> = [
  { id: 'yes', label: 'Yes' },
  { id: 'partial', label: 'Partial' },
  { id: 'no', label: 'No' },
];

export function WrapUpModal({
  open,
  shift,
  nowMs,
  customMetrics,
  onClose,
  onSave,
  onDiscard,
}: WrapUpModalProps) {
  const [outcome, setOutcome] = useState<ShiftOutcome>('yes');
  const [wrapNote, setWrapNote] = useState('');
  const [metricId, setMetricId] = useState<string>('');
  const [metricValue, setMetricValue] = useState<string>('');
  const [confirmDiscard, setConfirmDiscard] = useState(false);
  const [frozenEndedAt, setFrozenEndedAt] = useState<number>(nowMs);
  const [saving, setSaving] = useState(false);

  const shiftId = shift?.id ?? null;

  useEffect(() => {
    if (open && shiftId && shift) {
      setOutcome('yes');
      setWrapNote('');
      const linked = customMetrics.find((m) => m.departmentId === shift.departmentId);
      setMetricId(linked?.id ?? '');
      setMetricValue('');
      setConfirmDiscard(false);
      setFrozenEndedAt(Date.now());
      setSaving(false);
    }
    // Intentionally reset only when opening the modal for a shift
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, shiftId]);

  if (!shift) return null;

  const dept = DEPARTMENT_MAP[shift.departmentId];
  const elapsedMs = getElapsedMs(shift, frozenEndedAt);
  const selectedMetric = customMetrics.find((m) => m.id === metricId);
  const linkedRoadmap = shift.roadmapTaskId ? ROADMAP_TASK_LOOKUP[shift.roadmapTaskId] : null;

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (saving) return;
    setSaving(true);
    const parsedVal = metricValue.trim() === '' ? null : Number(metricValue);
    try {
      await onSave({
        outcome,
        wrapNote: wrapNote.trim(),
        outputMetricId:
          metricId && parsedVal !== null && Number.isFinite(parsedVal) ? metricId : null,
        outputValue:
          metricId && parsedVal !== null && Number.isFinite(parsedVal) ? parsedVal : null,
        endedAt: frozenEndedAt,
      });
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const handleDiscard = async () => {
    if (!confirmDiscard) {
      setConfirmDiscard(true);
      return;
    }
    await onDiscard();
    onClose();
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Wrap Up"
      subtitle={`${dept.name} · ${formatElapsedClock(elapsedMs)}`}
    >
      <form onSubmit={handleSubmit} className="space-y-5">
        <div className="rounded-2xl border border-white/[0.06] bg-[#111114] px-4 py-3">
          <div className="flex items-center justify-between gap-2">
            <div className="text-[11px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
              Objective
            </div>
            {linkedRoadmap && (
              <span className="rounded-md bg-white/[0.08] px-2 py-0.5 text-[10.5px] font-semibold text-white">
                W{String(linkedRoadmap.week.weekNumber).padStart(2, '0')} · P{linkedRoadmap.task.priority}
              </span>
            )}
          </div>
          <div className="mt-1 text-[14.5px] font-medium text-white">{shift.objective}</div>
          {linkedRoadmap?.task.doneWhen && (
            <div className="mt-1.5 text-[12px] text-[#8E8E93]">
              Completion test: {linkedRoadmap.task.doneWhen}
            </div>
          )}
        </div>

        {linkedRoadmap && (
          <div className="rounded-2xl border border-white/[0.06] bg-[#141418] px-4 py-3">
            <div className="text-[11px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
              Roadmap Reflection Prompt
            </div>
            <p className="mt-1 text-[12.5px] leading-relaxed text-[#D1D1D6]">
              {linkedRoadmap.week.reflectionPrompt}
            </p>
          </div>
        )}

        <div>
          <span className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            Objective completed?
          </span>
          <div className="grid grid-cols-3 gap-2 rounded-2xl border border-white/[0.06] bg-[#111114] p-1">
            {OUTCOMES.map((opt) => {
              const active = outcome === opt.id;
              return (
                <button
                  key={opt.id}
                  type="button"
                  onClick={() => setOutcome(opt.id)}
                  className={[
                    'rounded-xl py-2.5 text-[13.5px] font-semibold transition-all duration-150',
                    active ? 'bg-white text-[#060608]' : 'text-[#8E8E93] hover:text-white',
                  ].join(' ')}
                >
                  {opt.label}
                </button>
              );
            })}
          </div>
          {linkedRoadmap && outcome === 'yes' && (
            <p className="mt-1.5 text-[11.5px] text-[#8E8E93]">
              Saving as &ldquo;Yes&rdquo; will automatically mark this task complete and advance your queue.
            </p>
          )}
        </div>

        <div>
          <label
            htmlFor="wrap-note"
            className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            1-line wrap note / evidence path
          </label>
          <input
            id="wrap-note"
            type="text"
            maxLength={500}
            value={wrapNote}
            onChange={(e) => setWrapNote(e.target.value)}
            placeholder="File saved, pages locked, or exact next step…"
            className="oled-input"
          />
        </div>

        {customMetrics.length > 0 && (
          <div>
            <label
              htmlFor="wrap-metric"
              className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
            >
              Output metric (optional)
            </label>
            <div className="grid grid-cols-[1fr_110px] gap-2.5">
              <select
                id="wrap-metric"
                value={metricId}
                onChange={(e) => setMetricId(e.target.value)}
                className="oled-input"
              >
                <option value="">None</option>
                {customMetrics.map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.name} ({m.unit || 'count'})
                  </option>
                ))}
              </select>
              <input
                type="number"
                step="any"
                inputMode="decimal"
                value={metricValue}
                onChange={(e) => setMetricValue(e.target.value)}
                disabled={!metricId}
                placeholder={selectedMetric?.unit ? `+ ${selectedMetric.unit}` : '+ qty'}
                className="oled-input tabular-nums disabled:opacity-40"
              />
            </div>
          </div>
        )}

        <div className="flex items-center justify-between gap-3 pt-1">
          <button
            type="button"
            onClick={() => void handleDiscard()}
            className={`text-[13px] font-medium transition-colors ${
              confirmDiscard
                ? 'text-white underline underline-offset-4'
                : 'text-[#6E6E73] hover:text-[#AEAEB2]'
            }`}
          >
            {confirmDiscard ? 'Tap again to discard' : 'Discard shift'}
          </button>

          <button type="submit" disabled={saving} className="oled-btn-primary">
            {saving ? 'Saving…' : 'Save Shift'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
