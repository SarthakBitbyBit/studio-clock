import type { RoadmapWeek } from '../types';
import { ROADMAP_2027 } from './roadmap2027';
import { ROADMAP_2028 } from './roadmap2028';

export const ROADMAP_WEEKS: RoadmapWeek[] = [...ROADMAP_2027, ...ROADMAP_2028];

export const ROADMAP_BY_WEEK_KEY: Record<string, RoadmapWeek> = Object.fromEntries(
  ROADMAP_WEEKS.map((w) => [w.weekKey, w]),
);

export const ROADMAP_TASK_LOOKUP: Record<
  string,
  { week: RoadmapWeek; task: RoadmapWeek['tasks'][number] }
> = {};

for (const week of ROADMAP_WEEKS) {
  for (const task of week.tasks) {
    ROADMAP_TASK_LOOKUP[task.id] = { week, task };
  }
}
