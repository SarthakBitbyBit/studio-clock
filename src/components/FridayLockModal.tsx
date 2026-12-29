import { useEffect, useState, type FormEvent } from 'react';
import { Check } from 'lucide-react';
import { formatWeekLabel } from '../lib/date';
import type { WeeklyLock } from '../types';
import { Modal } from './Modal';

interface FridayLockModalProps {
  open: boolean;
  weekKey: string;
  lock: WeeklyLock | undefined;
  suggestedTitle?: string;
  suggestedNote?: string;
  onClose: () => void;
  onSave: (lock: Omit<WeeklyLock, 'updatedAt'>) => Promise<void> | void;
}

export function FridayLockModal({
  open,
  weekKey,
  lock,
  suggestedTitle,
  suggestedNote,
  onClose,
  onSave,
}: FridayLockModalProps) {
  const [title, setTitle] = useState('');
  const [note, setNote] = useState('');
  const [shipped, setShipped] = useState(false);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (open) {
      setTitle(lock?.title || suggestedTitle || '');
      setNote(lock?.note || suggestedNote || '');
      setShipped(lock?.shipped ?? false);
      setSaving(false);
    }
    // Reset form only when opening or switching week
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, weekKey]);

  const handleSubmit = async (e: FormEvent) => {
    e.preventDefault();
    if (saving) return;
    setSaving(true);
    try {
      await onSave({
        weekKey,
        title: title.trim(),
        note: note.trim(),
        shipped,
        shippedAt: shipped ? (lock?.shippedAt ?? Date.now()) : null,
      });
      onClose();
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Friday Lock"
      subtitle={`Week of ${formatWeekLabel(weekKey)}`}
    >
      <form onSubmit={handleSubmit} className="space-y-4">
        <div>
          <label
            htmlFor="friday-lock-title"
            className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            Weekly Deliverable
          </label>
          <input
            id="friday-lock-title"
            type="text"
            autoFocus
            maxLength={160}
            value={title}
            onChange={(e) => setTitle(e.target.value)}
            placeholder="e.g., Lock Act II outline"
            className="oled-input"
          />
        </div>

        <div>
          <label
            htmlFor="friday-lock-note"
            className="mb-2 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
          >
            Definition of Done (optional)
          </label>
          <textarea
            id="friday-lock-note"
            rows={3}
            maxLength={500}
            value={note}
            onChange={(e) => setNote(e.target.value)}
            placeholder="Short note on what makes it shipped."
            className="oled-input resize-none"
          />
        </div>

        <button
          type="button"
          onClick={() => setShipped((s) => !s)}
          className={[
            'flex w-full items-center justify-between rounded-2xl border px-4 py-3 text-left transition-colors',
            shipped
              ? 'border-white/30 bg-white/[0.08] text-white'
              : 'border-white/[0.07] bg-[#111114] text-[#AEAEB2] hover:border-white/[0.14]',
          ].join(' ')}
        >
          <span className="text-[14px] font-medium">
            {shipped ? 'Marked as shipped' : 'Mark as shipped'}
          </span>
          <span
            className={[
              'flex h-6 w-6 items-center justify-center rounded-full border transition-colors',
              shipped ? 'border-white bg-white text-[#060608]' : 'border-[#5A5A60] bg-transparent',
            ].join(' ')}
          >
            {shipped && <Check className="h-3.5 w-3.5" strokeWidth={2.75} />}
          </span>
        </button>

        <div className="flex items-center justify-end gap-2.5 pt-2">
          <button type="button" onClick={onClose} className="oled-btn-secondary">
            Cancel
          </button>
          <button type="submit" disabled={saving} className="oled-btn-primary">
            {saving ? 'Saving…' : 'Save Lock'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
