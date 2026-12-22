import { useMemo, useState } from 'react';
import { formatHoursNumber, formatNumberCompact } from '../lib/date';
import {
  computeDepartmentSplits,
  computeOutcomeSummary,
  filterShiftsByRange,
  sumDurationMs,
  type StatsRange,
} from '../lib/stats';
import type { StudioDataSnapshot } from '../types';

interface StatsViewProps {
  data: StudioDataSnapshot;
  nowMs: number;
  onOpenSettings: () => void;
}

const RANGES: Array<{ id: StatsRange; label: string }> = [
  { id: 'week', label: 'This week' },
  { id: '7d', label: '7 days' },
  { id: '30d', label: '30 days' },
  { id: 'all', label: 'All time' },
];

export function StatsView({ data, nowMs, onOpenSettings }: StatsViewProps) {
  const [range, setRange] = useState<StatsRange>('week');
  const { shifts, settings, customMetrics } = data;

  const filteredShifts = useMemo(
    () => filterShiftsByRange(shifts, range, nowMs),
    [shifts, range, nowMs],
  );

  const totalMs = sumDurationMs(filteredShifts);
  const weeklyGoalMs = Math.max(1, settings.weeklyGoalHours) * 3600000;
  const weekShifts = useMemo(
    () => filterShiftsByRange(shifts, 'week', nowMs),
    [shifts, nowMs],
  );
  const weekMs = sumDurationMs(weekShifts);
  const weekGoalPct = Math.min(100, Math.round((weekMs / weeklyGoalMs) * 100));

  const goalMultiplier = range === '30d' ? 30 / 7 : 1;
  const splits = useMemo(
    () => computeDepartmentSplits(filteredShifts, settings, goalMultiplier),
    [filteredShifts, settings, goalMultiplier],
  );
  const outcomes = useMemo(() => computeOutcomeSummary(filteredShifts), [filteredShifts]);

  return (
    <div className="space-y-4">
      {/* Period filter + hero totals */}
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div className="inline-flex rounded-full border border-white/[0.06] bg-[#121215] p-1">
          {RANGES.map((opt) => (
            <button
              key={opt.id}
              type="button"
              onClick={() => setRange(opt.id)}
              className={[
                'rounded-full px-3.5 py-1.5 text-[12.5px] font-medium transition-colors',
                range === opt.id ? 'bg-white text-[#060608]' : 'text-[#8E8E93] hover:text-white',
              ].join(' ')}
            >
              {opt.label}
            </button>
          ))}
        </div>

        <button
          type="button"
          onClick={onOpenSettings}
          className="oled-btn-ghost text-[12.5px]"
        >
          Edit targets
        </button>
      </div>

      {/* Top stats bento row */}
      <div className="grid grid-cols-2 gap-3.5 sm:gap-4 lg:grid-cols-3">
        <div className="bento-card p-5">
          <div className="text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            Total Logged
          </div>
          <div className="mt-3 flex items-baseline gap-1.5">
            <span className="tabular-nums text-[40px] font-bold leading-none tracking-[-0.03em] text-white">
              {formatHoursNumber(totalMs)}
            </span>
            <span className="text-[16px] font-medium text-[#8E8E93]">hrs</span>
          </div>
          <div className="tabular-nums mt-2 text-[12.5px] text-[#8E8E93]">
            {filteredShifts.length} {filteredShifts.length === 1 ? 'shift' : 'shifts'}
          </div>
        </div>

        <div className="bento-card p-5">
          <div className="text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            Completion Rate
          </div>
          <div className="mt-3 flex items-baseline gap-1">
            <span className="tabular-nums text-[40px] font-bold leading-none tracking-[-0.03em] text-white">
              {Math.round(outcomes.completionRate)}
            </span>
            <span className="text-[16px] font-medium text-[#8E8E93]">%</span>
          </div>
          <div className="tabular-nums mt-2 text-[12.5px] text-[#8E8E93]">
            {outcomes.yes} yes · {outcomes.partial} partial · {outcomes.no} no
          </div>
        </div>

        <div className="bento-card col-span-2 p-5 lg:col-span-1">
          <div className="text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            This Week vs Goal
          </div>
          <div className="mt-3 flex items-baseline gap-1.5">
            <span className="tabular-nums text-[40px] font-bold leading-none tracking-[-0.03em] text-white">
              {formatHoursNumber(weekMs)}
            </span>
            <span className="tabular-nums text-[15px] font-medium text-[#8E8E93]">
              / {settings.weeklyGoalHours} hrs
            </span>
          </div>
          <div className="mt-3 h-2 overflow-hidden rounded-full bg-[#26262C]">
            <div
              className="h-full rounded-full bg-white transition-[width] duration-500 ease-out"
              style={{ width: `${weekGoalPct}%` }}
            />
          </div>
        </div>
      </div>

      {/* Department split actual vs target comparison */}
      <section className="bento-card p-5 sm:p-6">
        <div className="mb-5 flex flex-wrap items-end justify-between gap-2">
          <div>
            <h2 className="text-[18px] font-bold tracking-tight text-white">
              Department Split
            </h2>
            <p className="mt-0.5 text-[13px] text-[#8E8E93]">
              Actual share vs. target split (white bar = actual, vertical marker = target)
            </p>
          </div>
          <span className="tabular-nums text-[12px] text-[#6E6E73]">
            {splits.map((s) => `${s.targetPct}`).join(' / ')}
          </span>
        </div>

        {filteredShifts.length === 0 ? (
          <div className="rounded-[20px] border border-dashed border-white/[0.08] bg-[#111114]/60 px-4 py-10 text-center">
            <p className="text-[14px] font-medium text-[#AEAEB2]">No shifts in this timeframe</p>
            <p className="mt-1 text-[12.5px] text-[#6E6E73]">
              Log your first shift to compare actual time against your department targets.
            </p>
          </div>
        ) : (
          <div className="space-y-5">
            {splits.map((split) => {
              const actualRounded = Math.round(split.actualPct);
              const deltaRounded = Math.round(split.deltaPct);
              const deltaStr =
                deltaRounded > 0 ? `+${deltaRounded}%` : `${deltaRounded}%`;

              return (
                <div key={split.department.id}>
                  <div className="mb-2 flex items-baseline justify-between gap-3">
                    <div className="min-w-0">
                      <span className="text-[15px] font-semibold text-white">
                        {split.department.name}
                      </span>
                      <span className="tabular-nums ml-2 text-[12.5px] text-[#8E8E93]">
                        {formatHoursNumber(split.totalMs)} hrs · {split.shiftCount}{' '}
                        {split.shiftCount === 1 ? 'shift' : 'shifts'}
                      </span>
                    </div>
                    <div className="tabular-nums shrink-0 text-right">
                      <span className="text-[15px] font-bold text-white">
                        {actualRounded}%
                      </span>
                      <span className="ml-1.5 text-[12.5px] text-[#8E8E93]">
                        / {split.targetPct}% ({deltaStr})
                      </span>
                    </div>
                  </div>

                  <div className="relative h-3.5 w-full overflow-hidden rounded-full bg-[#242429]">
                    {/* Actual fill */}
                    <div
                      className="h-full rounded-full bg-white transition-[width] duration-500 ease-out"
                      style={{ width: `${Math.min(100, split.actualPct)}%` }}
                    />
                    {/* Target marker tick */}
                    <div
                      aria-hidden="true"
                      className="absolute inset-y-0 w-[2px] bg-[#8E8E93]"
                      style={{ left: `calc(${Math.min(100, split.targetPct)}% - 1px)` }}
                    />
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>

      {/* Custom tracked counters summary */}
      {customMetrics.length > 0 && (
        <section className="bento-card p-5 sm:p-6">
          <h2 className="mb-4 text-[18px] font-bold tracking-tight text-white">
            Output Counters
          </h2>
          <div className="grid grid-cols-2 gap-3 sm:grid-cols-3">
            {customMetrics.map((m) => (
              <div
                key={m.id}
                className="rounded-[20px] border border-white/[0.06] bg-[#111114] p-4"
              >
                <div className="flex items-baseline gap-1.5">
                  <span className="tabular-nums text-[28px] font-bold leading-none text-white">
                    {formatNumberCompact(m.value)}
                  </span>
                  {m.unit && (
                    <span className="text-[13px] text-[#8E8E93]">{m.unit}</span>
                  )}
                </div>
                <div className="mt-2 truncate text-[13.5px] text-[#D1D1D6]">{m.name}</div>
              </div>
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
