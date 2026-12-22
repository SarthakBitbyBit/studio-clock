import { useEffect, useState, type FormEvent } from 'react';
import { Minus, Plus, Trash2 } from 'lucide-react';
import { DEPARTMENTS } from '../constants';
import { formatNumberCompact } from '../lib/date';
import type { CustomMetric, DepartmentId } from '../types';
import { Modal } from './Modal';

interface CustomMetricModalProps {
  open: boolean;
  metric: CustomMetric | null;
  onClose: () => void;
  onSave: (input: {
    id?: string;
    name: string;
    unit: string;
    departmentId: DepartmentId | null;
    value: number;
    createdAt?: number;
  }) => Promise<unknown> | void;
  onAdjust: (metricId: string, delta: number) => Promise<void> | void;
  onDelete: (metricId: string) => Promise<void> | void;
}

const PRESETS = [
  { name: 'Pages written', unit: 'pages', departmentId: 'writers_room' as DepartmentId },
  { name: 'Monologue takes', unit: 'takes', departmentId: 'actors_gym' as DepartmentId },
  { name: 'Scenes broken down', unit: 'scenes', departmentId: 'directors_chair' as DepartmentId },
];

export function CustomMetricModal({
  open,
  metric,
  onClose,
  onSave,
  onAdjust,
  onDelete,
}: CustomMetricModalProps) {
  const isEditing = Boolean(metric);
  const [name, setName] = useState('');
  const [unit, setUnit] = useState('');
  const [departmentId, setDepartmentId] = useState<DepartmentId | ''>('');
  const [valueStr, setValueStr] = useState('0');
  const [deltaStr, setDeltaStr] = useState('1');
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [showEditFields, setShowEditFields] = useState(!metric);
  const [saving, setSaving] = useState(false);

  const metricId = metric?.id ?? null;

  useEffect(() => {
    if (open) {
      setName(metric?.name ?? '');
      setUnit(metric?.unit ?? '');
      setDepartmentId(metric?.departmentId ?? '');
      setValueStr(String(metric?.value ?? 0));
      setDeltaStr('1');
      setConfirmDelete(false);
      setShowEditFields(!metric);
      setSaving(false);
    }
    // Reset form only when opening or switching metrics
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, metricId]);

  const handleSave = async (e: FormEvent) => {
    e.preventDefault();
    if (!name.trim() || saving) return;
    setSaving(true);
    const numVal = Number(valueStr);
    try {
      await onSave({
        id: metric?.id,
        name: name.trim(),
        unit: unit.trim(),
        departmentId: departmentId || null,
        value: Number.isFinite(numVal) ? numVal : 0,
        createdAt: metric?.createdAt,
      });
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const handleQuickAdjust = async (sign: 1 | -1) => {
    if (!metric) return;
    const mag = Math.abs(Number(deltaStr));
    if (!Number.isFinite(mag) || mag === 0) return;
    await onAdjust(metric.id, sign * mag);
  };

  const handleDelete = async () => {
    if (!metric) return;
    if (!confirmDelete) {
      setConfirmDelete(true);
      return;
    }
    await onDelete(metric.id);
    onClose();
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title={isEditing ? metric!.name : 'New Counter'}
      subtitle={
        isEditing
          ? 'Log output or edit counter settings.'
          : 'Track pages written, monologue takes, or any studio output.'
      }
    >
      {isEditing && !showEditFields && metric ? (
        <div className="space-y-5">
          <div className="flex flex-col items-center justify-center rounded-[22px] border border-white/[0.06] bg-[#111114] py-6">
            <div className="flex items-baseline gap-2">
              <span className="tabular-nums text-[48px] font-bold leading-none tracking-tight text-white">
                {formatNumberCompact(metric.value)}
              </span>
              {metric.unit && (
                <span className="text-[18px] font-medium text-[#8E8E93]">{metric.unit}</span>
              )}
            </div>
          </div>

          <div className="grid grid-cols-[1fr_auto_auto] gap-2.5">
            <input
              type="number"
              step="any"
              inputMode="decimal"
              value={deltaStr}
              onChange={(e) => setDeltaStr(e.target.value)}
              aria-label="Adjustment amount"
              className="oled-input tabular-nums"
            />
            <button
              type="button"
              onClick={() => void handleQuickAdjust(-1)}
              aria-label="Subtract amount"
              className="flex h-[46px] w-[46px] items-center justify-center rounded-2xl border border-white/[0.08] bg-[#1C1C20] text-white transition-colors hover:bg-[#27272D]"
            >
              <Minus className="h-4 w-4" />
            </button>
            <button
              type="button"
              onClick={() => void handleQuickAdjust(1)}
              aria-label="Add amount"
              className="flex h-[46px] w-[46px] items-center justify-center rounded-2xl bg-white text-[#060608] transition-colors hover:bg-white/90"
            >
              <Plus className="h-4 w-4" strokeWidth={2.4} />
            </button>
          </div>

          <div className="flex flex-wrap gap-2">
            {[1, 5, 10].map((step) => (
              <button
                key={step}
                type="button"
                onClick={() => void onAdjust(metric.id, step)}
                className="oled-btn-secondary tabular-nums px-3.5 py-1.5 text-[13px]"
              >
                +{step}
              </button>
            ))}
          </div>

          <div className="flex items-center justify-between border-t border-white/[0.06] pt-4">
            <button
              type="button"
              onClick={() => void handleDelete()}
              className="oled-btn-ghost text-[#8E8E93] hover:text-white"
            >
              <Trash2 className="h-3.5 w-3.5" />
              {confirmDelete ? 'Confirm delete' : 'Delete'}
            </button>
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={() => setShowEditFields(true)}
                className="oled-btn-secondary py-2 text-[13px]"
              >
                Edit details
              </button>
              <button type="button" onClick={onClose} className="oled-btn-primary py-2 text-[13px]">
                Done
              </button>
            </div>
          </div>
        </div>
      ) : (
        <form onSubmit={handleSave} className="space-y-4">
          {!isEditing && (
            <div>
              <span className="mb-2 block text-[11.5px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
                Quick presets
              </span>
              <div className="flex flex-wrap gap-1.5">
                {PRESETS.map((p) => (
                  <button
                    key={p.name}
                    type="button"
                    onClick={() => {
                      setName(p.name);
                      setUnit(p.unit);
                      setDepartmentId(p.departmentId);
                    }}
                    className="rounded-full border border-white/[0.08] bg-[#121215] px-3 py-1.5 text-[12px] text-[#D1D1D6] transition-colors hover:border-white/20 hover:text-white"
                  >
                    {p.name}
                  </button>
                ))}
              </div>
            </div>
          )}

          <div>
            <label
              htmlFor="metric-name"
              className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
            >
              Name
            </label>
            <input
              id="metric-name"
              type="text"
              required
              maxLength={80}
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="e.g., Pages written"
              className="oled-input"
            />
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label
                htmlFor="metric-unit"
                className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
              >
                Unit
              </label>
              <input
                id="metric-unit"
                type="text"
                maxLength={32}
                value={unit}
                onChange={(e) => setUnit(e.target.value)}
                placeholder="pages"
                className="oled-input"
              />
            </div>

            <div>
              <label
                htmlFor="metric-value"
                className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
              >
                Current value
              </label>
              <input
                id="metric-value"
                type="number"
                step="any"
                inputMode="decimal"
                value={valueStr}
                onChange={(e) => setValueStr(e.target.value)}
                className="oled-input tabular-nums"
              />
            </div>
          </div>

          <div>
            <label
              htmlFor="metric-dept"
              className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
            >
              Default department (optional)
            </label>
            <select
              id="metric-dept"
              value={departmentId}
              onChange={(e) => setDepartmentId(e.target.value as DepartmentId | '')}
              className="oled-input"
            >
              <option value="">Any department</option>
              {DEPARTMENTS.map((dept) => (
                <option key={dept.id} value={dept.id}>
                  {dept.name}
                </option>
              ))}
            </select>
          </div>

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
                disabled={!name.trim() || saving}
                className="oled-btn-primary"
              >
                {saving ? 'Saving…' : isEditing ? 'Save Changes' : 'Add Counter'}
              </button>
            </div>
          </div>
        </form>
      )}
    </Modal>
  );
}
