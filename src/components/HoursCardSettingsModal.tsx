import { Check } from 'lucide-react';
import type { HoursCardRange } from '../types';
import { Modal } from './Modal';

interface HoursCardSettingsModalProps {
  open: boolean;
  range: HoursCardRange;
  onClose: () => void;
  onSelectRange: (range: HoursCardRange) => Promise<void> | void;
  onOpenFullSettings: () => void;
}

const OPTIONS: Array<{ id: HoursCardRange; title: string; desc: string }> = [
  { id: 'week', title: 'This week', desc: 'Monday through Sunday total' },
  { id: '7d', title: 'Last 7 days', desc: 'Rolling 7-day window' },
  { id: 'all', title: 'All time', desc: 'Cumulative logged studio hours' },
];

export function HoursCardSettingsModal({
  open,
  range,
  onClose,
  onSelectRange,
  onOpenFullSettings,
}: HoursCardSettingsModalProps) {
  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Hours Display"
      subtitle="Choose the timeframe shown on the Hours logged card."
    >
      <div className="space-y-2.5">
        {OPTIONS.map((opt) => {
          const selected = opt.id === range;
          return (
            <button
              key={opt.id}
              type="button"
              onClick={async () => {
                await onSelectRange(opt.id);
                onClose();
              }}
              className={[
                'flex w-full items-center justify-between rounded-2xl border px-4 py-3.5 text-left transition-colors',
                selected
                  ? 'border-white/30 bg-white/[0.08] text-white'
                  : 'border-white/[0.06] bg-[#111114] text-[#D1D1D6] hover:border-white/[0.14]',
              ].join(' ')}
            >
              <div>
                <div className="text-[14.5px] font-semibold text-white">{opt.title}</div>
                <div className="text-[12.5px] text-[#8E8E93]">{opt.desc}</div>
              </div>
              {selected && <Check className="h-4 w-4 text-white" strokeWidth={2.5} />}
            </button>
          );
        })}
      </div>

      <div className="mt-5 flex items-center justify-between border-t border-white/[0.06] pt-4">
        <button
          type="button"
          onClick={() => {
            onClose();
            onOpenFullSettings();
          }}
          className="oled-btn-ghost"
        >
          Edit weekly goal…
        </button>
        <button type="button" onClick={onClose} className="oled-btn-secondary py-2 text-[13px]">
          Done
        </button>
      </div>
    </Modal>
  );
}
