import { useMemo, useState } from 'react';
import {
  formatDurationShort,
  formatShortDate,
  getRolling3Months,
  toDateKey,
} from '../lib/date';
import type { DaySummary } from '../lib/stats';

interface HeatmapProps {
  dailyMap: Record<string, DaySummary>;
  nowMs: number;
  onSelectDate?: (dateKey: string) => void;
}

export function Heatmap({ dailyMap, nowMs, onSelectDate }: HeatmapProps) {
  const months = useMemo(() => getRolling3Months(nowMs), [nowMs]);
  const todayKey = useMemo(() => toDateKey(nowMs), [nowMs]);
  const [activeKey, setActiveKey] = useState<string | null>(null);

  const activeSummary = activeKey ? dailyMap[activeKey] : undefined;

  return (
    <div className="w-full">
      <div
        className="grid grid-cols-3 gap-2.5 sm:gap-4"
        onMouseLeave={() => setActiveKey(null)}
      >
        {months.map((month) => (
          <div key={`${month.year}-${month.month}`} className="flex flex-col items-center">
            <span className="mb-3 text-[12px] font-medium tracking-tight text-[#E5E5EA]">
              {month.label}
            </span>
            <div className="grid grid-flow-col grid-rows-7 gap-[2px] sm:gap-[3px]">
              {month.cells.map((cell, idx) => {
                if (!cell.dateKey) {
                  return (
                    <span
                      key={`pad-${month.month}-${idx}`}
                      className="h-[11px] w-[11px] sm:h-[12px] sm:w-[12px]"
                      aria-hidden="true"
                    />
                  );
                }

                const key = cell.dateKey;
                const summary = dailyMap[key];
                const hasShift = Boolean(summary && summary.count > 0);
                const isSelected = activeKey === key;
                const isToday = key === todayKey;

                const label = hasShift
                  ? `${formatShortDate(key)}: ${summary!.count} ${
                      summary!.count === 1 ? 'shift' : 'shifts'
                    }, ${formatDurationShort(summary!.totalMs)}`
                  : `${formatShortDate(key)}: No shifts`;

                return (
                  <button
                    key={key}
                    type="button"
                    aria-label={label}
                    title={label}
                    onMouseEnter={() => setActiveKey(key)}
                    onFocus={() => setActiveKey(key)}
                    onBlur={() => setActiveKey((curr) => (curr === key ? null : curr))}
                    onClick={(e) => {
                      e.stopPropagation();
                      if (activeKey === key && onSelectDate) {
                        onSelectDate(key);
                      } else {
                        setActiveKey(key);
                      }
                    }}
                    className="group flex h-[11px] w-[11px] items-center justify-center rounded-full focus:outline-none sm:h-[12px] sm:w-[12px]"
                  >
                    <span
                      className={[
                        'block rounded-full transition-transform duration-150',
                        hasShift
                          ? summary!.count >= 2
                            ? 'h-[6px] w-[6px] bg-white shadow-[0_0_10px_rgba(255,255,255,0.85)]'
                            : 'h-[5.5px] w-[5.5px] bg-white shadow-[0_0_8px_rgba(255,255,255,0.55)]'
                          : cell.isFuture
                            ? 'h-[4.5px] w-[4.5px] bg-[#222226]'
                            : 'h-[4.5px] w-[4.5px] bg-[#34343A]',
                        isSelected ? 'scale-150 ring-2 ring-white/40' : 'group-hover:scale-125',
                        !hasShift && isToday ? 'ring-1 ring-[#6E6E73]' : '',
                      ].join(' ')}
                    />
                  </button>
                );
              })}
            </div>
          </div>
        ))}
      </div>

      {/* Subtle inline tooltip readout on hover/tap */}
      <div className="mt-3 flex min-h-[18px] items-center justify-center">
        {activeKey ? (
          <button
            type="button"
            onClick={(e) => {
              e.stopPropagation();
              if (onSelectDate) onSelectDate(activeKey);
            }}
            className="tabular-nums rounded-full border border-white/[0.08] bg-[#121215] px-2.5 py-0.5 text-[11px] font-medium text-[#D1D1D6] transition-colors hover:border-white/20 hover:text-white"
          >
            {formatShortDate(activeKey)}
            {' · '}
            {activeSummary
              ? `${activeSummary.count} ${activeSummary.count === 1 ? 'shift' : 'shifts'} · ${formatDurationShort(activeSummary.totalMs)}`
              : 'No shifts'}
          </button>
        ) : (
          <span className="text-[11px] text-[#5A5A60]">
            Last 3 months · Tap a dot for details
          </span>
        )}
      </div>
    </div>
  );
}
