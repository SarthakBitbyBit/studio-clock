import { useMemo, useState } from 'react';
import {
  AlertTriangle,
  Check,
  ChevronDown,
  ChevronUp,
  Clock,
  ExternalLink,
  Play,
  Search,
} from 'lucide-react';
import { DEPARTMENT_MAP } from '../constants';
import { ROADMAP_WEEKS } from '../data/roadmap';
import { getActiveTier, getCurrentRoadmapWeek, getEffectiveLoad } from '../lib/roadmapEngine';
import type {
  CapacityTier,
  DepartmentId,
  RoadmapWeekProgress,
  WeekLoadType,
} from '../types';

interface RoadmapViewProps {
  roadmapProgress: Record<string, RoadmapWeekProgress>;
  nowMs: number;
  hasActiveShift: boolean;
  onSelectTier: (weekKey: string, tier: CapacityTier) => Promise<void> | void;
  onSetLoadOverride: (weekKey: string, load: WeekLoadType | null) => Promise<void> | void;
  onToggleTask: (weekKey: string, taskId: string, forceDone?: boolean) => Promise<void> | void;
  onStartTaskShift: (
    deptId: DepartmentId,
    objective: string,
    roadmapTaskId: string,
  ) => Promise<void> | void;
}

const QUARTERS = ['ALL', 'Preflight', 'Q1', 'Q2', 'Q3', 'Q4', 'Q5', 'Q6', 'Q7', 'Q8', 'GATES'] as const;

const LOAD_OPTIONS: Array<{ id: WeekLoadType; label: string }> = [
  { id: 'preflight', label: 'Preflight' },
  { id: 'term', label: 'Term' },
  { id: 'exam', label: 'Exam / Maintenance' },
  { id: 'recovery', label: 'Recovery' },
  { id: 'shoot', label: 'Shoot Block' },
  { id: 'vacation', label: 'Vacation' },
  { id: 'performance', label: 'Show Week' },
];

export function RoadmapView({
  roadmapProgress,
  nowMs,
  hasActiveShift,
  onSelectTier,
  onSetLoadOverride,
  onToggleTask,
  onStartTaskShift,
}: RoadmapViewProps) {
  const { week: currentWeek } = getCurrentRoadmapWeek(nowMs);
  const [quarterFilter, setQuarterFilter] = useState<(typeof QUARTERS)[number]>(
    () => (currentWeek.quarter as (typeof QUARTERS)[number]) || 'Q1',
  );
  const [search, setSearch] = useState('');
  const [expandedWeekKey, setExpandedWeekKey] = useState<string>(currentWeek.weekKey);

  const filteredWeeks = useMemo(() => {
    const q = search.trim().toLowerCase();
    return ROADMAP_WEEKS.filter((w) => {
      if (quarterFilter === 'GATES' && !w.gate) return false;
      if (
        quarterFilter !== 'ALL' &&
        quarterFilter !== 'GATES' &&
        w.quarter !== quarterFilter
      ) {
        return false;
      }
      if (!q) return true;
      return (
        w.objective.toLowerCase().includes(q) ||
        w.deliverable.toLowerCase().includes(q) ||
        (w.gate?.title.toLowerCase().includes(q) ?? false) ||
        w.tasks.some(
          (t) =>
            t.title.toLowerCase().includes(q) || t.projectTag.toLowerCase().includes(q),
        )
      );
    });
  }, [quarterFilter, search]);

  return (
    <div className="space-y-4">
      {/* Quarter Filter & Search */}
      <section className="bento-card p-4 sm:p-5">
        <div className="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div>
            <h2 className="text-[18px] font-bold tracking-tight text-white">
              104-Week Unified Master Plan
            </h2>
            <p className="mt-0.5 text-[12.5px] text-[#8E8E93]">
              30 Dec 2026 – 31 Dec 2028 · Pilot 9 Dec 2027 (Hard ceiling 28 Jan 2028) → Fests → 2+/wk drop
            </p>
          </div>
          <button
            type="button"
            onClick={() => {
              setQuarterFilter(currentWeek.quarter as (typeof QUARTERS)[number]);
              setExpandedWeekKey(currentWeek.weekKey);
              setSearch('');
            }}
            className="oled-btn-secondary self-start text-[12px] sm:self-auto"
          >
            Jump to current ({currentWeek.weekNumber === 0 ? 'Preflight' : `W${currentWeek.weekNumber}`})
          </button>
        </div>

        <div className="mt-4 flex flex-wrap gap-1.5">
          {QUARTERS.map((q) => {
            const active = quarterFilter === q;
            return (
              <button
                key={q}
                type="button"
                onClick={() => setQuarterFilter(q)}
                className={[
                  'rounded-full px-3 py-1 text-[12px] font-semibold transition-colors',
                  active
                    ? 'bg-white text-[#060608]'
                    : 'border border-white/[0.08] bg-[#121216] text-[#8E8E93] hover:text-white',
                ].join(' ')}
              >
                {q === 'ALL' ? 'All 105' : q === 'GATES' ? 'Gates' : q}
              </button>
            );
          })}
        </div>

        <div className="relative mt-3">
          <Search className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-[#6E6E73]" />
          <input
            type="text"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Search weeks, tasks, tags (RASM, FYEO, IFP, FEATURE)…"
            className="oled-input pl-10 text-[13.5px]"
          />
        </div>
      </section>

      {/* Weeks List */}
      <div className="space-y-3">
        {filteredWeeks.map((week) => {
          const prog = roadmapProgress[week.weekKey];
          const effectiveLoad = getEffectiveLoad(week, prog);
          const activeTier = getActiveTier(week, prog);
          const doneSet = new Set(prog?.completedTaskIds ?? []);
          const isCurrent = week.weekKey === currentWeek.weekKey;
          const isExpanded = expandedWeekKey === week.weekKey;
          const doneCount = week.tasks.filter((t) => doneSet.has(t.id)).length;

          return (
            <article
              key={week.weekKey}
              className={`bento-card overflow-hidden transition-colors ${
                isCurrent ? 'border-white/25' : ''
              }`}
            >
              <button
                type="button"
                onClick={() =>
                  setExpandedWeekKey(isExpanded ? '' : week.weekKey)
                }
                className="flex w-full items-start justify-between gap-3 p-4 text-left sm:p-5"
              >
                <div className="min-w-0 flex-1">
                  <div className="flex flex-wrap items-center gap-1.5 text-[11px]">
                    <span
                      className={`rounded-md px-2 py-0.5 font-bold ${
                        isCurrent
                          ? 'bg-white text-[#060608]'
                          : 'bg-white/[0.08] text-white'
                      }`}
                    >
                      {week.weekNumber === 0
                        ? 'W00 · Preflight'
                        : `W${String(week.weekNumber).padStart(2, '0')}`}
                    </span>
                    <span className="text-[#8E8E93]">
                      {week.startDate} → {week.endDate}
                    </span>
                    <span className="text-[#6E6E73]">·</span>
                    <span className="text-[#AEAEB2] uppercase">{effectiveLoad}</span>
                    {week.gate && (
                      <span className="inline-flex items-center gap-1 rounded-md border border-white/20 bg-white/[0.08] px-1.5 py-0.5 font-semibold text-white">
                        <AlertTriangle className="h-3 w-3" />
                        {week.gate.title}
                      </span>
                    )}
                    {week.reviewTriggers.includes('monthly') && (
                      <span className="rounded-md border border-white/[0.08] px-1.5 py-0.5 text-[#D1D1D6]">
                        Monthly Review
                      </span>
                    )}
                    {week.reviewTriggers.includes('quarterly') && (
                      <span className="rounded-md border border-white/[0.08] px-1.5 py-0.5 text-[#D1D1D6]">
                        Quarter Scorecard
                      </span>
                    )}
                  </div>

                  <h3 className="mt-1.5 text-[15.5px] font-semibold tracking-tight text-white">
                    {week.objective}
                  </h3>
                  <p className="mt-0.5 text-[12.5px] text-[#8E8E93]">
                    Deliverable: {week.deliverable}
                  </p>
                </div>

                <div className="flex shrink-0 items-center gap-2.5">
                  <span className="tabular-nums text-[12px] font-medium text-[#AEAEB2]">
                    {doneCount}/{week.tasks.length}
                  </span>
                  {isExpanded ? (
                    <ChevronUp className="h-4 w-4 text-[#8E8E93]" />
                  ) : (
                    <ChevronDown className="h-4 w-4 text-[#8E8E93]" />
                  )}
                </div>
              </button>

              {isExpanded && (
                <div className="space-y-4 border-t border-white/[0.06] bg-[#101014]/70 p-4 sm:p-5">
                  {/* Controls Row */}
                  <div className="flex flex-wrap items-center justify-between gap-3">
                    <div className="flex items-center gap-2">
                      <span className="text-[11.5px] font-medium text-[#8E8E93]">Tier:</span>
                      {(['low', 'standard', 'stretch'] as const).map((tier) => (
                        <button
                          key={tier}
                          type="button"
                          onClick={() => void onSelectTier(week.weekKey, tier)}
                          className={`rounded-full px-2.5 py-1 text-[11px] font-semibold transition-colors ${
                            activeTier === tier
                              ? 'bg-white text-[#060608]'
                              : 'border border-white/[0.08] text-[#8E8E93] hover:text-white'
                          }`}
                        >
                          {tier} ({week.hours[tier]}h)
                        </button>
                      ))}
                    </div>

                    <div className="flex items-center gap-2">
                      <label
                        htmlFor={`load-${week.weekKey}`}
                        className="text-[11.5px] text-[#8E8E93]"
                      >
                        Semester override:
                      </label>
                      <select
                        id={`load-${week.weekKey}`}
                        value={prog?.loadOverride ?? ''}
                        onChange={(e) => {
                          const val = e.target.value as WeekLoadType | '';
                          void onSetLoadOverride(week.weekKey, val === '' ? null : val);
                        }}
                        className="rounded-xl border border-white/[0.08] bg-[#141418] px-2.5 py-1 text-[12px] text-white"
                      >
                        <option value="">Default ({week.load})</option>
                        {LOAD_OPTIONS.map((opt) => (
                          <option key={opt.id} value={opt.id}>
                            {opt.label}
                          </option>
                        ))}
                      </select>
                    </div>
                  </div>

                  {/* Gate Box */}
                  {week.gate && (
                    <div className="rounded-2xl border border-white/20 bg-white/[0.05] p-3.5 text-[12.5px]">
                      <div className="font-bold text-white">
                        {week.gate.title} · {week.gate.date}
                      </div>
                      <p className="mt-1 text-[#D1D1D6]">
                        Pass requires: {week.gate.passCriteria}
                      </p>
                      <p className="mt-0.5 text-[#8E8E93]">
                        If it fails: {week.gate.failAction}
                      </p>
                    </div>
                  )}

                  {/* Tasks */}
                  <div className="space-y-2">
                    {week.tasks.map((task) => {
                      const checked = doneSet.has(task.id);
                      const dept = DEPARTMENT_MAP[task.departmentId];
                      return (
                        <div
                          key={task.id}
                          className="flex flex-wrap items-center justify-between gap-2 rounded-2xl border border-white/[0.06] bg-[#141418] px-3.5 py-2.5"
                        >
                          <div className="flex min-w-0 flex-1 items-start gap-2.5">
                            <button
                              type="button"
                              onClick={() => void onToggleTask(week.weekKey, task.id)}
                              className={`mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded-full border transition-colors ${
                                checked
                                  ? 'border-white bg-white text-[#060608]'
                                  : 'border-white/25 text-transparent hover:border-white'
                              }`}
                            >
                              <Check className="h-3 w-3" strokeWidth={2.5} />
                            </button>
                            <div className="min-w-0">
                              <div className="flex flex-wrap items-center gap-1.5 text-[11px] text-[#8E8E93]">
                                <span className="rounded bg-white/[0.1] px-1.5 font-semibold text-white">
                                  P{task.priority}
                                </span>
                                <span>[{task.projectTag}]</span>
                                <span>·</span>
                                <span>{dept.shortName}</span>
                                <span>·</span>
                                <span className="inline-flex items-center gap-0.5">
                                  <Clock className="h-3 w-3" />
                                  {task.estimatedMinutes}m
                                </span>
                              </div>
                              <p
                                className={`mt-0.5 text-[13.5px] font-medium ${
                                  checked ? 'text-[#6E6E73] line-through' : 'text-white'
                                }`}
                              >
                                {task.title}
                              </p>
                              {task.resourceUrl && (
                                <a
                                  href={task.resourceUrl}
                                  target="_blank"
                                  rel="noopener noreferrer"
                                  className="mt-1 inline-flex items-center gap-1 text-[11.5px] text-[#D1D1D6] underline decoration-white/25 underline-offset-4 hover:text-white"
                                >
                                  Open link
                                  <ExternalLink className="h-3 w-3" />
                                </a>
                              )}
                            </div>
                          </div>

                          <button
                            type="button"
                            disabled={hasActiveShift}
                            onClick={() =>
                              void onStartTaskShift(
                                task.departmentId,
                                `[${task.projectTag}] ${task.title}`,
                                task.id,
                              )
                            }
                            className="oled-btn-secondary px-3 py-1.5 text-[12px]"
                          >
                            <Play className="h-3 w-3 fill-current" />
                            Start
                          </button>
                        </div>
                      );
                    })}
                  </div>

                  {/* Metadata */}
                  <div className="grid grid-cols-1 gap-2.5 text-[12.5px] sm:grid-cols-2">
                    <div className="rounded-xl border border-white/[0.05] bg-[#141418] p-3">
                      <div className="text-[11px] font-semibold uppercase tracking-wider text-[#8E8E93]">
                        Done When
                      </div>
                      <p className="mt-1 text-[#D1D1D6]">{week.doneWhen}</p>
                    </div>
                    <div className="rounded-xl border border-white/[0.05] bg-[#141418] p-3">
                      <div className="text-[11px] font-semibold uppercase tracking-wider text-[#8E8E93]">
                        If Week Collapses (Fallback)
                      </div>
                      <p className="mt-1 text-[#D1D1D6]">{week.fallback}</p>
                    </div>
                  </div>

                  {week.networkingTarget && (
                    <div className="rounded-xl border border-white/[0.06] bg-[#141418] px-3.5 py-2.5 text-[12.5px] text-[#D1D1D6]">
                      <span className="font-semibold text-white">Monthly Outreach: </span>
                      {week.networkingTarget}
                    </div>
                  )}

                  <div className="text-[12px] text-[#8E8E93]">
                    <span className="font-semibold text-[#C7C7CC]">Reflection: </span>
                    {week.reflectionPrompt}
                  </div>
                </div>
              )}
            </article>
          );
        })}
      </div>
    </div>
  );
}
