import type {
  DepartmentId,
  ProjectTag,
  ReviewTriggerKind,
  RoadmapGate,
  RoadmapTask,
  RoadmapWeek,
  TaskPriority,
  WeekLoadType,
} from '../types';

const QUARTER_MILESTONES: Record<string, string> = {
  Preflight: 'IFP file recovered & workspace locked before Week 1',
  Q1: 'IFP decided; RASM 2.0 locked & blocked; FYEO Gate 1 Rights settled',
  Q2: 'RASM staged & archived; Banner MOU signed; Portfolio v1 live; FYEO Pilot prepped',
  Q3: 'FYEO Pilot shot; Season Ep 3–7 drafted; Thespo 29 checked; BIRHA acted',
  Q4: 'FYEO Pilot locked & released 9 Dec 2027; Block 1 principal photography begun',
  Q5: 'Hard Pilot ceiling 28 Jan 2028 met; Principal 80% done; Feature logline picked',
  Q6: 'Full Season Ep 2–3 locked; Feature Treatment + pp 1–20; First paid job attempted',
  Q7: 'Pickups done; Full Series Master & Rights locked (Gate 6); Feature Act 1 done',
  Q8: 'FYEO Festivals → 2+ eps/week drop; Outreach & Portfolio v3; 2029 plan set',
};

function addDaysIso(isoDate: string, deltaDays: number): string {
  const [y, m, d] = isoDate.split('-').map(Number);
  const dt = new Date(Date.UTC(y, m - 1, d + deltaDays));
  const yy = dt.getUTCFullYear();
  const mm = String(dt.getUTCMonth() + 1).padStart(2, '0');
  const dd = String(dt.getUTCDate()).padStart(2, '0');
  return `${yy}-${mm}-${dd}`;
}

export function t(
  id: string,
  priority: TaskPriority,
  dayOffset: number,
  kind: RoadmapTask['kind'],
  departmentId: DepartmentId,
  projectTag: ProjectTag,
  estimatedMinutes: number,
  title: string,
  resourceUrl?: string,
  doneWhen?: string,
): RoadmapTask {
  return {
    id,
    title,
    priority,
    dayOffset,
    kind,
    departmentId,
    projectTag,
    estimatedMinutes,
    ...(resourceUrl ? { resourceUrl } : {}),
    ...(doneWhen ? { doneWhen } : {}),
  };
}

export interface CompactWeekInput {
  n: number;
  quarter: string;
  load: WeekLoadType;
  objective: string;
  tasks: RoadmapTask[];
  deliverable: string;
  doneWhen: string;
  fallback: string;
  hours: [number, number, number];
  reflection: string;
  triggers?: ReviewTriggerKind[];
  gate?: RoadmapGate;
  networking?: string;
}

export function buildWeek(input: CompactWeekInput): RoadmapWeek {
  const weekKey = addDaysIso('2026-12-28', input.n * 7);
  const endDate = addDaysIso(weekKey, 6);
  const triggers: ReviewTriggerKind[] = input.triggers
    ? [...input.triggers]
    : ['weekly'];
  if (!triggers.includes('weekly')) triggers.unshift('weekly');
  if (input.gate && !triggers.includes('gate')) triggers.push('gate');

  return {
    weekNumber: input.n,
    weekKey,
    startDate: input.n === 0 ? '2026-12-30' : weekKey,
    endDate,
    quarter: input.quarter,
    quarterMilestone: QUARTER_MILESTONES[input.quarter] ?? '',
    load: input.load,
    objective: input.objective,
    tasks: input.tasks,
    deliverable: input.deliverable,
    doneWhen: input.doneWhen,
    fallback: input.fallback,
    hours: {
      low: input.hours[0],
      standard: input.hours[1],
      stretch: input.hours[2],
    },
    ...(input.gate ? { gate: input.gate } : {}),
    ...(input.networking ? { networkingTarget: input.networking } : {}),
    reflectionPrompt: input.reflection,
    reviewTriggers: triggers,
  };
}
