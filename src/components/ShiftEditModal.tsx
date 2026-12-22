import { useEffect, useState, type FormEvent } from 'react';
import { Trash2 } from 'lucide-react';
import { DEPARTMENTS } from '../constants';
import { parseDateKey, toDateKey } from '../lib/date';
import type { SaveShiftInput } from '../hooks/useStudioStore';
import type { CustomMetric, DepartmentId, Shift, ShiftOutcome } from '../types';
import { Modal } from './Modal';

interface ShiftEditModalProps {
  open: boolean;
  shift: Shift | null;
  defaultDateKey?: string;
  customMetrics: CustomMetric[];
  onClose: () => void;
  onSave: (input: SaveShiftInput) => Promise<void> | void;
  onDelete: (shiftId: string) => Promise<void> | void;
}

const OUTCOMES: Array<{ id: ShiftOutcome; label: string }> = [
  { id: 'yes', label: 'Yes' },
  { id: 'partial', label: 'Partial' },
  { id: 'no', label: 'No' },
];

export function ShiftEditModal({
  open,
  shift,
  defaultDateKey,
  customMetrics,
  onClose,
  onSave,
  onDelete,
}: ShiftEditModalProps) {
  const isEditing = Boolean(shift);
  const [departmentId, setDepartmentId] = useState<DepartmentId>('writers_room');
  const [objective, setObjective] = useState('');
  const [dateKey, setDateKey] = useState(() => defaultDateKey ?? toDateKey());
  const [durationMinutes, setDurationMinutes] = useState('60');
  const [outcome, setOutcome] = useState<ShiftOutcome>('yes');
  const [wrapNote, setWrapNote] = useState('');
  const [outputMetricId, setOutputMetricId] = useState('');
  const [outputValueStr, setOutputValueStr] = useState('');
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [saving, setSaving] = useState(false);

  const shiftId = shift?.id ?? null;

  useEffect(() => {
    if (!open) return;
    if (shift) {
      setDepartmentId(shift.departmentId);
      setObjective(shift.objective);
      setDateKey(shift.dateKey);
      setDurationMinutes(String(Math.max(1, Math.round(shift.durationMs / 60000))));
      setOutcome(shift.outcome);
      setWrapNote(shift.wrapNote ?? '');
      setOutputMetricId(shift.outputMetricId ?? '');
      setOutputValueStr(
        shift.outputValue !== null && shift.outputValue !== undefined
          ? String(shift.outputValue)
          : '',
      );
    } else {
      setDepartmentId('writers_room');
      setObjective('');
      setDateKey(defaultDateKey ?? toDateKey());
      setDurationMinutes('60');
      setOutcome('yes');
      setWrapNote('');
      setOutputMetricId('');
      setOutputValueStr('');
    }
    setConfirmDelete(false);
    setSaving(false);
    // Reset form only when opening or switching shift
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, shiftId, defaultDateKey]);

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!objective.trim() || saving) return;
    setSaving(true);
    const mins = Math.max(0, Number(durationMinutes) || 0);
    const durationMs = Math.round(mins * 60000);
    const baseDate = parseDateKey(dateKey || toDateKey());
    const startedAt =
      shift && shift.dateKey === dateKey ? shift.startedAt : baseDate.getTime() - durationMs;
    const endedAt = Math.max(startedAt, startedAt + durationMs);
    const parsedOutput = outputValueStr.trim() === '' ? null : Number(outputValueStr);

    try {
      await onSave({
        id: shift?.id,
        departmentId,
        objective: objective.trim(),
        startedAt,
        endedAt,
        durationMs,
        dateKey: dateKey || toDateKey(),
        outcome,
        wrapNote: wrapNote.trim(),
        outputMetricId:
          outputMetricId && parsedOutput !== null && Number.isFinite(parsedOutput)
            ? outputMetricId
            : null,
        outputValue:
          outputMetricId && parsedOutput !== null && Number.isFinite(parsedOutput)
            ? parsedOutput
            : null,
        createdAt: shift?.createdAt,
      });
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const handleDelete = async () => {
    if (!shift) return;
    if (!confirmDelete) {
      setConfirmDelete(true);
      return;
    }
    await onDelete(shift.id);
    onClose();
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={isEditing ? 'Edit Shift' : 'Log Shift'}
      subtitle={isEditing ? 'Update details or remove this shift.' : 'Add a manual shift entry.'}
    >
      <form onSubmit={handleSubmit} className="space-y-4">
        <div>
          <label
            htmlFor="edit-shift-dept"
            className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            Department
          </label>
          <select
            id="edit-shift-dept"
            value={departmentId}
            onChange={(e) => setDepartmentId(e.target.value as DepartmentId)}
            className="oled-input"
          >
            {DEPARTMENTS.map((dept) => (
              <option key={dept.id} value={dept.id}>
                {dept.name}
              </option>
            ))}
          </select>
        </div>

        <div>
          <label
            htmlFor="edit-shift-objective"
            className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            Objective
          </label>
          <input
            id="edit-shift-objective"
            type="text"
            required
            maxLength={240}
            value={objective}
            onChange={(e) => setObjective(e.target.value)}
            placeholder="What was the single focus?"
            className="oled-input"
          />
        </div>

        <div className="grid grid-cols-2 gap-3">
          <div>
            <label
              htmlFor="edit-shift-date"
              className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
            >
              Date
            </label>
            <input
              id="edit-shift-date"
              type="date"
              required
              value={dateKey}
              onChange={(e) => setDateKey(e.target.value)}
              className="oled-input tabular-nums"
            />
          </div>
          <div>
            <label
              htmlFor="edit-shift-duration"
              className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
            >
              Duration (min)
            </label>
            <input
              id="edit-shift-duration"
              type="number"
              min={0}
              max={1440}
              step={1}
              required
              inputMode="numeric"
              value={durationMinutes}
              onChange={(e) => setDurationMinutes(e.target.value)}
              className="oled-input tabular-nums"
            />
          </div>
        </div>

        <div>
          <span className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            Outcome
          </span>
          <div className="grid grid-cols-3 gap-2 rounded-2xl border border-white/[0.06] bg-[#111114] p-1">
            {OUTCOMES.map((opt) => (
              <button
                key={opt.id}
                type="button"
                onClick={() => setOutcome(opt.id)}
                className={[
                  'rounded-xl py-2 text-[13px] font-semibold transition-colors',
                  outcome === opt.id ? 'bg-white text-[#060608]' : 'text-[#8E8E93] hover:text-white',
                ].join(' ')}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div>
          <label
            htmlFor="edit-shift-note"
            className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            Wrap note
          </label>
          <input
            id="edit-shift-note"
            type="text"
            maxLength={500}
            value={wrapNote}
            onChange={(e) => setWrapNote(e.target.value)}
            placeholder="Optional 1-line note"
            className="oled-input"
          />
        </div>

        {customMetrics.length > 0 && (
          <div className="grid grid-cols-[1fr_100px] gap-2.5">
            <select
              aria-label="Linked counter"
              value={outputMetricId}
              onChange={(e) => setOutputMetricId(e.target.value)}
              className="oled-input"
            >
              <option value="">No linked counter</option>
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
              disabled={!outputMetricId}
              value={outputValueStr}
              onChange={(e) => setOutputValueStr(e.target.value)}
              placeholder="qty"
              className="oled-input tabular-nums disabled:opacity-40"
            />
          </div>
        )}

        <div className="flex items-center justify-between gap-2 pt-2">
          {isEditing ? (
            <button
              type="button"
              onClick={() => void handleDelete()}
              className="oled-btn-ghost text-[#8E8E93] hover:text-white"
            >
              <Trash2 className="h-3.5 w-3.5" />
              {confirmDelete ? 'Confirm delete' : 'Delete'}
            </button>
          ) : (
            <span />
          )}

          <div className="flex items-center gap-2">
            <button type="button" onClick={onClose} className="oled-btn-secondary">
              Cancel
            </button>
            <button
              type="submit"
              disabled={!objective.trim() || saving}
              className="oled-btn-primary"
            >
              {saving ? 'Saving…' : isEditing ? 'Save Changes' : 'Add Shift'}
            </button>
          </div>
        </div>
      </form>
    </Modal>
  );
}
