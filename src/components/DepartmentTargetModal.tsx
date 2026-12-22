import { useEffect, useState, type FormEvent } from 'react';
import { DEPARTMENT_MAP } from '../constants';
import type { DepartmentId, DepartmentTargets } from '../types';
import { Modal } from './Modal';

interface DepartmentTargetModalProps {
  open: boolean;
  departmentId: DepartmentId | null;
  targets: DepartmentTargets;
  weeklyGoalHours: number;
  onClose: () => void;
  onSaveTarget: (departmentId: DepartmentId, pct: number) => Promise<void> | void;
  onOpenFullSettings: () => void;
}

export function DepartmentTargetModal({
  open,
  departmentId,
  targets,
  weeklyGoalHours,
  onClose,
  onSaveTarget,
  onOpenFullSettings,
}: DepartmentTargetModalProps) {
  const [pctStr, setPctStr] = useState('0');
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (open && departmentId) {
      setPctStr(String(targets[departmentId] ?? 0));
      setSaving(false);
    }
  }, [open, departmentId, targets]);

  if (!departmentId) return null;
  const dept = DEPARTMENT_MAP[departmentId];
  const parsed = Number(pctStr);
  const clamped = Number.isFinite(parsed) ? Math.min(100, Math.max(0, parsed)) : 0;
  const otherTotal = Object.entries(targets).reduce(
    (sum, [key, val]) => (key === departmentId ? sum : sum + val),
    0,
  );
  const totalWithThis = Math.round((otherTotal + clamped) * 10) / 10;
  const impliedHours = ((weeklyGoalHours * clamped) / 100).toFixed(1);

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (saving) return;
    setSaving(true);
    try {
      await onSaveTarget(departmentId, clamped);
      onClose();
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal open={open} onClose={onClose} title={dept.name} subtitle={dept.description}>
      <form onSubmit={handleSubmit} className="space-y-4">
        <div>
          <label
            htmlFor="dept-target-pct"
            className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            Target Split (%)
          </label>
          <div className="flex items-center gap-3">
            <input
              id="dept-target-pct"
              type="number"
              min={0}
              max={100}
              step={1}
              inputMode="numeric"
              value={pctStr}
              onChange={(e) => setPctStr(e.target.value)}
              className="oled-input tabular-nums text-[18px] font-semibold"
            />
            <span className="tabular-nums shrink-0 text-[13px] text-[#8E8E93]">
              ≈ {impliedHours} hrs/wk
            </span>
          </div>
          <p className="mt-2 text-[12px] text-[#8E8E93]">
            Combined department split:{' '}
            <span
              className={`tabular-nums font-medium ${
                totalWithThis === 100 ? 'text-white' : 'text-[#D1D1D6]'
              }`}
            >
              {totalWithThis}%
            </span>
            {totalWithThis !== 100 ? ' (adjust all four in Settings to balance to 100%)' : ''}
          </p>
        </div>

        <div className="flex items-center justify-between pt-2">
          <button
            type="button"
            onClick={() => {
              onClose();
              onOpenFullSettings();
            }}
            className="oled-btn-ghost"
          >
            Edit all targets…
          </button>
          <div className="flex items-center gap-2">
            <button type="button" onClick={onClose} className="oled-btn-secondary">
              Cancel
            </button>
            <button type="submit" disabled={saving} className="oled-btn-primary">
              {saving ? 'Saving…' : 'Save'}
            </button>
          </div>
        </div>
      </form>
    </Modal>
  );
}
