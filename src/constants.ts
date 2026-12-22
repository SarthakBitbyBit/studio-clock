import type { DepartmentId, DepartmentMeta, StudioSettings } from './types';

export const DEPARTMENTS: DepartmentMeta[] = [
  {
    id: 'writers_room',
    name: "Writers' Room",
    shortName: 'Writing',
    defaultTargetPct: 40,
    description: 'Pages, outlines, structure, and dialogue passes.',
  },
  {
    id: 'directors_chair',
    name: "Director's Chair",
    shortName: 'Directing',
    defaultTargetPct: 30,
    description: 'Shot lists, lookbooks, rehearsals, and edit notes.',
  },
  {
    id: 'actors_gym',
    name: "Actor's Gym",
    shortName: 'Acting',
    defaultTargetPct: 15,
    description: 'Monologues, scene work, voice, and camera reps.',
  },
  {
    id: 'production_hustle',
    name: 'Production & Hustle',
    shortName: 'Production',
    defaultTargetPct: 15,
    description: 'Pitching, scheduling, casting, and outreach.',
  },
];

export const DEPARTMENT_MAP: Record<DepartmentId, DepartmentMeta> = {
  writers_room: DEPARTMENTS[0],
  directors_chair: DEPARTMENTS[1],
  actors_gym: DEPARTMENTS[2],
  production_hustle: DEPARTMENTS[3],
};

export const DEPARTMENT_IDS: DepartmentId[] = DEPARTMENTS.map((d) => d.id);

export const DEFAULT_WEEKLY_GOAL_HOURS = 10;

export function createDefaultSettings(): StudioSettings {
  return {
    weeklyGoalHours: DEFAULT_WEEKLY_GOAL_HOURS,
    departmentTargets: {
      writers_room: 40,
      directors_chair: 30,
      actors_gym: 15,
      production_hustle: 15,
    },
    hoursCardRange: 'week',
    updatedAt: 0,
  };
}

export const STORAGE_KEYS = {
  activeShift: 'studio-clock:activeShift:v1',
  localSnapshot: 'studio-clock:snapshot:v1',
  localModeChosen: 'studio-clock:localMode:v1',
  activeShiftClearedAt: 'studio-clock:activeShiftClearedAt:v1',
} as const;

export const SCHEMA_VERSION = 1 as const;
