import { useEffect, useState, type FormEvent } from 'react';
import { DEPARTMENTS } from '../constants';
import type { DepartmentId } from '../types';
import { Modal } from './Modal';

interface ClockInModalProps {
  open: boolean;
  initialDepartmentId: DepartmentId;
  hasActiveShift: boolean;
  onClose: () => void;
  onStart: (departmentId: DepartmentId, objective: string) => Promise<void> | void;
}

export function ClockInModal({
  open,
  initialDepartmentId,
  hasActiveShift,
  onClose,
  onStart,
}: ClockInModalProps) {
  const [departmentId, setDepartmentId] = useState<DepartmentId>(initialDepartmentId);
  const [objective, setObjective] = useState('');
  const [submitting, setSubmitting] = useState(false);

  useEffect(() => {
    if (open) {
      setDepartmentId(initialDepartmentId);
      setObjective('');
      setSubmitting(false);
    }
  }, [open, initialDepartmentId]);

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (!objective.trim() || submitting) return;
    setSubmitting(true);
    try {
      await onStart(departmentId, objective.trim());
      onClose();
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Start Shift"
      subtitle="Pick one department and define one concrete objective."
    >
      <form onSubmit={handleSubmit} className="space-y-5">
        {hasActiveShift && (
          <p className="rounded-2xl border border-white/[0.08] bg-[#121215] px-3.5 py-2.5 text-[12.5px] text-[#AEAEB2]">
            A shift is already running. Clock out first before starting a new one.
          </p>
        )}

        <div>
          <label className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            Department
          </label>
          <div className="grid grid-cols-2 gap-2.5">
            {DEPARTMENTS.map((dept) => {
              const selected = dept.id === departmentId;
              return (
                <button
                  key={dept.id}
                  type="button"
                  onClick={() => setDepartmentId(dept.id)}
                  className={[
                    'rounded-2xl border px-3.5 py-3 text-left transition-all duration-150',
                    selected
                      ? 'border-white bg-white text-[#060608]'
                      : 'border-white/[0.07] bg-[#121215] text-white hover:border-white/[0.15]',
                  ].join(' ')}
                >
                  <div className="text-[13.5px] font-semibold leading-tight">
                    {dept.name}
                  </div>
                  <div
                    className={`mt-1 text-[11.5px] ${
                      selected ? 'text-[#48484D]' : 'text-[#8E8E93]'
                    }`}
                  >
                    {dept.shortName}
                  </div>
                </button>
              );
            })}
          </div>
        </div>

        <div>
          <label
            htmlFor="shift-objective"
            className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            Shift Objective
          </label>
          <input
            id="shift-objective"
            type="text"
            autoFocus
            maxLength={240}
            value={objective}
            onChange={(e) => setObjective(e.target.value)}
            placeholder="e.g., Draft scene 14–16 dialogue pass"
            className="oled-input"
            required
          />
        </div>

        <div className="flex items-center justify-end gap-2.5 pt-1">
          <button type="button" onClick={onClose} className="oled-btn-secondary">
            Cancel
          </button>
          <button
            type="submit"
            disabled={!objective.trim() || submitting || hasActiveShift}
            className="oled-btn-primary"
          >
            {submitting ? 'Starting…' : 'Start Shift'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
