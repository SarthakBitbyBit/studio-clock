import { Pause, Play, Square } from 'lucide-react';
import { DEPARTMENT_MAP } from '../constants';
import { formatElapsedClock } from '../lib/date';
import { getElapsedMs } from '../lib/stats';
import type { ActiveShift } from '../types';

interface ActiveShiftBannerProps {
  shift: ActiveShift;
  nowMs: number;
  onTogglePause: () => void;
  onClockOut: () => void;
}

export function ActiveShiftBanner({
  shift,
  nowMs,
  onTogglePause,
  onClockOut,
}: ActiveShiftBannerProps) {
  const dept = DEPARTMENT_MAP[shift.departmentId];
  const elapsedMs = getElapsedMs(shift, nowMs);

  return (
    <div
      role="region"
      aria-label="Active shift timer"
      className="bento-card mb-4 overflow-hidden border-white/[0.12] bg-[#17171B] px-4 py-3.5 sm:px-5 sm:py-4"
    >
      <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span
              className={[
                'h-2 w-2 shrink-0 rounded-full',
                shift.isPaused ? 'border border-[#8E8E93] bg-transparent' : 'animate-pulse bg-white',
              ].join(' ')}
              aria-hidden="true"
            />
            <span className="text-[12px] font-medium uppercase tracking-[0.08em] text-[#8E8E93]">
              {dept.name} · {shift.isPaused ? 'Paused' : 'In shift'}
            </span>
          </div>
          <p className="mt-1 truncate text-[15px] font-semibold tracking-tight text-white">
            {shift.objective}
          </p>
        </div>

        <div className="flex items-center justify-between gap-2.5 sm:justify-end">
          <span className="tabular-nums text-[24px] font-bold leading-none tracking-tight text-white sm:text-[26px]">
            {formatElapsedClock(elapsedMs)}
          </span>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onTogglePause}
              aria-label={shift.isPaused ? 'Resume shift' : 'Pause shift'}
              title={shift.isPaused ? 'Resume' : 'Pause'}
              className="flex h-9 w-9 items-center justify-center rounded-full border border-white/[0.1] bg-[#222227] text-white transition-colors hover:bg-[#2C2C32]"
            >
              {shift.isPaused ? (
                <Play className="h-4 w-4 translate-x-[0.5px]" strokeWidth={2} />
              ) : (
                <Pause className="h-4 w-4" strokeWidth={2} />
              )}
            </button>

            <button
              type="button"
              onClick={onClockOut}
              className="oled-btn-primary h-9 px-3.5 py-0 text-[13px]"
            >
              <Square className="h-3 w-3 fill-current" />
              Clock Out
            </button>
          </div>
        </div>
      </div>
    </div>
  );
}
