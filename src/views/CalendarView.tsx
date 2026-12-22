import { useEffect, useMemo, useState } from 'react';
import { ChevronLeft, ChevronRight, Edit3, Plus } from 'lucide-react';
import { DEPARTMENT_MAP } from '../constants';
import {
  formatDurationShort,
  formatMonthYear,
  formatShortDate,
  getMonthCalendarCells,
  parseDateKey,
  toDateKey,
  WEEKDAY_SHORT,
} from '../lib/date';
import { buildDailyShiftMap } from '../lib/stats';
import type { CustomMetric, Shift } from '../types';

interface CalendarViewProps {
  shifts: Shift[];
  customMetrics: CustomMetric[];
  initialSelectedDate: string | null;
  onClearInitialDate: () => void;
  onEditShift: (shift: Shift) => void;
  onAddManualShift: (dateKey: string) => void;
}

const OUTCOME_LABELS: Record<Shift['outcome'], string> = {
  yes: 'Completed',
  partial: 'Partial',
  no: 'Incomplete',
};

export function CalendarView({
  shifts,
  customMetrics,
  initialSelectedDate,
  onClearInitialDate,
  onEditShift,
  onAddManualShift,
}: CalendarViewProps) {
  const todayKey = toDateKey();
  const [selectedDate, setSelectedDate] = useState<string>(() => initialSelectedDate ?? todayKey);
  const [viewMonth, setViewMonth] = useState<{ year: number; month: number }>(() => {
    const base = parseDateKey(initialSelectedDate ?? todayKey);
    return { year: base.getFullYear(), month: base.getMonth() };
  });

  useEffect(() => {
    if (initialSelectedDate) {
      const base = parseDateKey(initialSelectedDate);
      setSelectedDate(initialSelectedDate);
      setViewMonth({ year: base.getFullYear(), month: base.getMonth() });
      onClearInitialDate();
    }
  }, [initialSelectedDate, onClearInitialDate]);

  const dailyMap = useMemo(() => buildDailyShiftMap(shifts), [shifts]);
  const cells = useMemo(
    () => getMonthCalendarCells(viewMonth.year, viewMonth.month, todayKey),
    [viewMonth, todayKey],
  );
  const metricMap = useMemo(() => {
    const map: Record<string, CustomMetric> = {};
    for (const m of customMetrics) map[m.id] = m;
    return map;
  }, [customMetrics]);

  const selectedDaySummary = dailyMap[selectedDate];
  const dayShifts = selectedDaySummary?.shifts ?? [];

  const goMonth = (delta: number) => {
    setViewMonth((prev) => {
      const d = new Date(prev.year, prev.month + delta, 1, 12, 0, 0, 0);
      return { year: d.getFullYear(), month: d.getMonth() };
    });
  };

  return (
    <div className="grid grid-cols-1 gap-4 lg:grid-cols-[1.05fr_1fr]">
      {/* Month calendar card */}
      <section className="bento-card p-5 sm:p-6">
        <div className="mb-5 flex items-center justify-between">
          <h2 className="text-[18px] font-bold tracking-tight text-white">
            {formatMonthYear(viewMonth.year, viewMonth.month)}
          </h2>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => {
                const now = new Date();
                setViewMonth({ year: now.getFullYear(), month: now.getMonth() });
                setSelectedDate(todayKey);
              }}
              className="oled-btn-ghost px-2.5 py-1 text-[12px]"
            >
              Today
            </button>
            <button
              type="button"
              onClick={() => goMonth(-1)}
              aria-label="Previous month"
              className="flex h-8 w-8 items-center justify-center rounded-full border border-white/[0.07] bg-[#1C1C20] text-[#AEAEB2] transition-colors hover:text-white"
            >
              <ChevronLeft className="h-4 w-4" />
            </button>
            <button
              type="button"
              onClick={() => goMonth(1)}
              aria-label="Next month"
              className="flex h-8 w-8 items-center justify-center rounded-full border border-white/[0.07] bg-[#1C1C20] text-[#AEAEB2] transition-colors hover:text-white"
            >
              <ChevronRight className="h-4 w-4" />
            </button>
          </div>
        </div>

        <div className="mb-2 grid grid-cols-7 text-center">
          {WEEKDAY_SHORT.map((day) => (
            <span
              key={day}
              className="py-1 text-[11px] font-medium uppercase tracking-[0.06em] text-[#6E6E73]"
            >
              {day.slice(0, 2)}
            </span>
          ))}
        </div>

        <div className="grid grid-cols-7 gap-1.5">
          {cells.map((cell) => {
            const summary = dailyMap[cell.dateKey];
            const hasShift = Boolean(summary && summary.count > 0);
            const isSelected = cell.dateKey === selectedDate;
            return (
              <button
                key={cell.dateKey}
                type="button"
                onClick={() => {
                  setSelectedDate(cell.dateKey);
                  if (!cell.inCurrentMonth) {
                    const d = parseDateKey(cell.dateKey);
                    setViewMonth({ year: d.getFullYear(), month: d.getMonth() });
                  }
                }}
                className={[
                  'tabular-nums relative flex h-11 flex-col items-center justify-center rounded-2xl text-[13.5px] transition-all duration-150',
                  isSelected
                    ? 'bg-white font-semibold text-[#060608]'
                    : cell.inCurrentMonth
                      ? 'text-white hover:bg-white/[0.06]'
                      : 'text-[#48484D] hover:bg-white/[0.04]',
                  !isSelected && cell.isToday ? 'ring-1 ring-white/25' : '',
                ].join(' ')}
              >
                <span>{cell.day}</span>
                {hasShift && (
                  <span
                    aria-hidden="true"
                    className={[
                      'mt-0.5 h-1.5 w-1.5 rounded-full',
                      isSelected
                        ? 'bg-[#060608]'
                        : 'bg-white shadow-[0_0_6px_rgba(255,255,255,0.6)]',
                    ].join(' ')}
                  />
                )}
              </button>
            );
          })}
        </div>
      </section>

      {/* Selected day shift list */}
      <section className="bento-card flex flex-col p-5 sm:p-6">
        <div className="mb-4 flex items-start justify-between gap-3">
          <div>
            <h2 className="text-[18px] font-bold tracking-tight text-white">
              {selectedDate === todayKey ? 'Today' : formatShortDate(selectedDate)}
            </h2>
            <p className="tabular-nums mt-0.5 text-[13px] text-[#8E8E93]">
              {dayShifts.length === 0
                ? 'No shifts logged'
                : `${dayShifts.length} ${dayShifts.length === 1 ? 'shift' : 'shifts'} · ${formatDurationShort(selectedDaySummary!.totalMs)}`}
            </p>
          </div>

          <button
            type="button"
            onClick={() => onAddManualShift(selectedDate)}
            className="oled-btn-secondary shrink-0 px-3 py-2 text-[12.5px]"
          >
            <Plus className="h-3.5 w-3.5" />
            Log shift
          </button>
        </div>

        {dayShifts.length === 0 ? (
          <div className="flex flex-1 flex-col items-center justify-center rounded-[20px] border border-dashed border-white/[0.08] bg-[#111114]/60 px-4 py-12 text-center">
            <p className="text-[14px] font-medium text-[#AEAEB2]">
              No shifts on {formatShortDate(selectedDate)}
            </p>
            <p className="mt-1 text-[12.5px] text-[#6E6E73]">
              Start a live timer from Studio or log a completed shift manually.
            </p>
          </div>
        ) : (
          <div className="space-y-2.5">
            {dayShifts.map((shift) => {
              const dept = DEPARTMENT_MAP[shift.departmentId];
              const metric = shift.outputMetricId ? metricMap[shift.outputMetricId] : null;
              return (
                <div
                  key={shift.id}
                  className="rounded-[20px] border border-white/[0.06] bg-[#111114] p-4 transition-colors hover:border-white/[0.12]"
                >
                  <div className="flex items-start justify-between gap-3">
                    <div className="min-w-0">
                      <div className="flex flex-wrap items-center gap-2 text-[11.5px] text-[#8E8E93]">
                        <span className="font-medium uppercase tracking-[0.06em] text-[#D1D1D6]">
                          {dept.name}
                        </span>
                        <span>·</span>
                        <span className="tabular-nums">{formatDurationShort(shift.durationMs)}</span>
                        <span>·</span>
                        <span>{OUTCOME_LABELS[shift.outcome]}</span>
                      </div>
                      <h3 className="mt-1 text-[15px] font-semibold tracking-tight text-white">
                        {shift.objective}
                      </h3>
                      {shift.wrapNote && (
                        <p className="mt-1 text-[13px] leading-relaxed text-[#8E8E93]">
                          {shift.wrapNote}
                        </p>
                      )}
                      {metric && shift.outputValue !== null && shift.outputValue !== undefined && (
                        <p className="tabular-nums mt-2 inline-flex rounded-full border border-white/[0.08] bg-[#19191E] px-2.5 py-0.5 text-[11.5px] text-[#D1D1D6]">
                          +{shift.outputValue} {metric.unit || metric.name}
                        </p>
                      )}
                    </div>

                    <button
                      type="button"
                      onClick={() => onEditShift(shift)}
                      aria-label={`Edit ${shift.objective}`}
                      title="Edit shift"
                      className="flex h-8 w-8 shrink-0 items-center justify-center rounded-full text-[#6E6E73] transition-colors hover:bg-white/[0.08] hover:text-white"
                    >
                      <Edit3 className="h-4 w-4" strokeWidth={1.85} />
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        )}
      </section>
    </div>
  );
}
