import type { ProjectTag } from '../types';

export interface ProjectBrief {
  id: ProjectTag;
  title: string;
  role: string;
  status: string;
  targetMilestone: string;
  criticalCheck: string;
  rules: string[];
}

export interface OpportunitySeed {
  id: string;
  name: string;
  fit: string;
  projectTag: ProjectTag;
  statusSummary: string;
  deadlineLabel: string;
  eventWindow: string;
  costLabel: string;
  url: string;
  rulesSummary: string;
  nextAction: string;
}

export interface LearningResourceSeed {
  id: string;
  category:
    | 'Dialogue & Character'
    | 'Directing & Staging'
    | 'Editing & Sound'
    | 'Production & Legal'
    | 'Screen & Theatre Study';
  title: string;
  language: string;
  cost: string;
  duration: string;
  url?: string;
  exercise: string;
}

export const PROJECTS_BRIEF: ProjectBrief[] = [
  {
    id: 'IFP',
    title: 'IFP Season 16 Short (7 min)',
    role: 'Co-writer, Co-director, Lead Actor, Co-producer',
    status: 'Recovering master file & verifying FirstCut Take 13 rules',
    targetMilestone: '10 Jan 2027 — FirstCut Take 13 deadline (submit 8 Jan if compliant)',
    criticalCheck: 'Master file, completion ≥ 30 Jan 2026, student IDs, original music, IFP credit line',
    rules: [
      'Must credit "This film was made for IFP Season 16" in title & end credits per IFP rules.',
      'Submit to FirstCut Take 13 only if 100% compliant and watchable; otherwise target BISFF.',
    ],
  },
  {
    id: 'RASM',
    title: 'RASM (90-min Original Play → v2.0)',
    role: 'Writer, Director, Producer',
    status: 'Feedback matrix & non-linear character rewrite starting Jan 2027',
    targetMilestone: '9–10 Apr 2027 SIU Auditorium performance → Thespo 29 (check July 2027)',
    criticalCheck: 'Thespo feedback sorted, written cast/dept owners, 2-cam + clean audio archive',
    rules: [
      'Every non-linear jump must change what the audience understands.',
      'You only own Direction & Producing; every other department has an owner and backup.',
      'Plan B: Pune indie venue (Sudarshan Rangmanch / Jyotsna Bhole / The Box) or staged reading.',
    ],
  },
  {
    id: 'FYEO',
    title: 'FOUR YOUR EYEZ ONLY (Series)',
    role: 'Creator, Writer, Director',
    status: 'Rights audit (Jan–Feb 2027) → Pilot lock (Oct 2027) → Pilot release 9 Dec 2027',
    targetMilestone: '9 Dec 2027 Pilot Release (Hard ceiling: 28 Jan 2028) → Festivals → 2+ eps/week drop',
    criticalCheck: 'Gate 1 Rights (28 Feb 2027): zero uncleared J. Cole music, lyrics, samples, or title',
    rules: [
      'Pilot releases 9 Dec 2027; absolute final fallback is 28 Jan 2028 (no fallback past Jan 28).',
      'Full series enters festivals/competitions first, then drops week-per-week (2+ episodes/week).',
      'Must hire/confirm original composer & lyricist; do not shoot main block without named budget.',
    ],
  },
  {
    id: 'PORTFOLIO',
    title: '2-Minute Portfolio, Banner & Credits (ISTRI / BIRHA)',
    role: 'Writer-Director & Actor (Informal Banner with Aryan)',
    status: 'Asset inventory Jan 2027 → Banner MOU Apr 2027 → Portfolio v1 Oct 2027',
    targetMilestone: 'Live 1-page site + 90s reel + verified CV by Oct 2027 (overhaul Dec 2028)',
    criticalCheck: 'Written Banner MOU with Aryan (IP, credits, split, exit); permissions on all clips',
    rules: [
      'Keep acting reel separate from directing reel; credit ISTRI (Rajanya Purohit) & BIRHA accurately.',
      'Never post daily grind vlogs; post only finished work, trailers, craft essays, or cleared stills.',
    ],
  },
  {
    id: 'FEATURE',
    title: '2028 Original Feature Screenplay',
    role: 'Writer-Director',
    status: 'Premise & logline Q1 2028 → Treatment Q2 2028 → Act 1 / Draft 1–2 Q3–Q4 2028',
    targetMilestone: 'Complete readable draft + NFDC/WAVES Lab pitch pack by Q4 2028',
    criticalCheck: 'Grows from original themes; distinct character voices; SWA registered when funded',
    rules: [
      'Build desire, need, wound, contradiction, and opposing system agency before drafting.',
      'CSE placements & degree outrank shoots if sleep or grades slip for two consecutive weeks.',
    ],
  },
  {
    id: 'OTT',
    title: '2028 OTT Series & Festival Short',
    role: 'Writer-Director',
    status: 'Optional 2028 festival short (10–12m) & OTT pilot bible once FYEO principal finishes',
    targetMilestone: 'IDSFFK / MAMI / OTT pitch queries in Q3–Q4 2028',
    criticalCheck: 'Only greenlight if FYEO post-production and CSE academics remain on schedule',
    rules: [
      'Strict 1-location economy (≤ 35 intentional shots) if shooting a 2028 festival short.',
    ],
  },
];

export const OPPORTUNITIES_SEED: OpportunitySeed[] = [
  {
    id: 'firstcut_13',
    name: 'FirstCut Take 13 (FLAME University, Pune)',
    fit: '5/5 (IFP Short)',
    projectTag: 'IFP',
    statusSummary: 'OPEN NOW',
    deadlineLabel: '10 Jan 2027 (submit 8 Jan)',
    eventWindow: '9–11 Feb 2027 · Pune',
    costLabel: 'Free (₹30k category prize)',
    url: 'https://filmfreeway.com/FirstCutTake13',
    rulesSummary: 'Fiction 5–20m; completed ≥ 30 Jan 2026; student IDs (Dir/DP/Ed/Writer/Sound); Eng subs; original.',
    nextAction: 'Recover master file 30 Dec; go/no-go 6 Jan; submit 8 Jan.',
  },
  {
    id: 'thespo_29',
    name: 'Thespo 29 (Prithvi Theatre, Mumbai)',
    fit: '5/5 (RASM 2.0)',
    projectTag: 'RASM',
    statusSummary: 'Check June–July 2027',
    deadlineLabel: 'Unannounced (historically July)',
    eventWindow: 'Screening Sep–Oct · Fest Dec 2027',
    costLabel: 'Low fee + Mumbai travel',
    url: 'https://www.thespo.org/',
    rulesSummary: 'Youth theatre for under-25s (historical: 60+ min, entire team ≤ 25). Verify 2027 call.',
    nextAction: 'Perform & record RASM Apr 2027; verify team ages & rules 1 Jun 2027.',
  },
  {
    id: 'bisff_2027',
    name: 'Bengaluru International Short Film Festival (BISFF)',
    fit: '3/5 (IFP Fallback)',
    projectTag: 'IFP',
    statusSummary: 'Opens 1 Feb 2027',
    deadlineLabel: '28 Feb / 31 Mar / 30 Apr 2027',
    eventWindow: '5–15 Aug 2027 · Hybrid',
    costLabel: '$10–$20 (~₹900+)',
    url: 'https://filmfreeway.com/bisffblr',
    rulesSummary: 'Oscar-qualifying; Indian section up to 30m; English subtitles.',
    nextAction: 'File ready 14 Feb; decide 26 Feb if FirstCut skipped or after.',
  },
  {
    id: 'seriesfest',
    name: 'SeriesFest (Independent Pilot / Digital Short)',
    fit: '4/5 (FYEO Pilot / Series)',
    projectTag: 'FYEO',
    statusSummary: 'Check 1 Sep 2027',
    deadlineLabel: 'Season 14 unannounced',
    eventWindow: '2028',
    costLabel: 'Check fee & attendance rule',
    url: 'https://seriesfest.com/submission-faqs/',
    rulesSummary: 'No premiere required, but work publicly streaming in USA is ineligible. 15p series deck.',
    nextAction: 'Lock Pilot & 15p pitch pack Oct 2027; check digital short rules.',
  },
  {
    id: 'diff_2027',
    name: 'Dharamshala International Film Festival (DIFF)',
    fit: '3/5 (FYEO Pilot)',
    projectTag: 'FYEO',
    statusSummary: 'Check May 2027 / 2028',
    deadlineLabel: 'Unannounced (2026 closed Aug)',
    eventWindow: 'Autumn',
    costLabel: 'Fee (no waivers noted in 2026)',
    url: 'https://filmfreeway.com/DharamshalaInternationalFilmFestival',
    rulesSummary: 'Shorts under 25m; requires premiere & NOT available publicly online.',
    nextAction: 'Keep Pilot/Series off public YouTube if pursuing DIFF.',
  },
  {
    id: 'mami_2027',
    name: 'MAMI Mumbai Film Festival (Independent / Dimensions)',
    fit: '4/5 (FYEO / 2028 Short)',
    projectTag: 'FYEO',
    statusSummary: 'Monitor Jun–Aug',
    deadlineLabel: 'Unannounced',
    eventWindow: 'Oct–Nov',
    costLabel: 'Verify waivers & DCP specs',
    url: 'https://www.mumbaifilmfestival.com/yrp/mami-select/mami-independent-registration.php',
    rulesSummary: 'Verify short runtime (< 20m) & Mumbai residency/premiere clauses before DCP.',
    nextAction: 'Check official call in Q2/Q3 before public release.',
  },
  {
    id: 'nfdc_waves_lab',
    name: "NFDC / WAVES Film Bazaar Screenwriters' Lab",
    fit: '3/5 (2028 Feature / Series)',
    projectTag: 'FEATURE',
    statusSummary: '2027–2028 Watchlist',
    deadlineLabel: 'Unannounced (2026 closed Aug)',
    eventWindow: 'Nov (Goa)',
    costLabel: '2026 reported ₹8,000–9,000',
    url: 'https://database.filmbazaarindia.com/programme/screenwriters-lab/features/',
    rulesSummary: 'Complete screenplay, SWA registration, English application. Apply only if funded.',
    nextAction: 'Target 2028 with completed Feature Draft 2 + funding.',
  },
  {
    id: 'waves_sony',
    name: 'WAVES Bazaar × Sony Pictures Networks India',
    fit: '4/5 (FYEO / OTT Series)',
    projectTag: 'FYEO',
    statusSummary: 'Check 1 Mar 2027',
    deadlineLabel: 'Monitor wavesbazaar.com',
    eventWindow: 'TBA',
    costLabel: 'Verify portal rights terms first',
    url: 'https://www.pib.gov.in/PressReleseDetailm.aspx?PRID=2339903&reg=3&lang=1',
    rulesSummary: 'Fiction series concept pitch; never upload FYEO before Gate 1 Rights & locked Pilot.',
    nextAction: 'Read portal terms 1 Mar 2027 after Gate 1.',
  },
  {
    id: 'idsffk_2028',
    name: 'IDSFFK (Kerala Short Fiction)',
    fit: '4/5 (2028 Short)',
    projectTag: 'OTT',
    statusSummary: 'Monitor Mar–Apr 2028',
    deadlineLabel: 'Historically May',
    eventWindow: 'Aug 2028',
    costLabel: '₹1,000 (2026 rate)',
    url: 'https://idsffk.in/',
    rulesSummary: 'Short fiction < 60m; English subtitles; Kerala premiere priority.',
    nextAction: 'Target in Q2 2028 if shooting the 10–12m short.',
  },
];

export const LEARNING_RESOURCES_SEED: LearningResourceSeed[] = [
  {
    id: 'res_masaan',
    category: 'Dialogue & Character',
    title: 'Masaan Screenplay (Film Companion)',
    language: 'Hindi / English',
    cost: 'Free (check access)',
    duration: '3h total',
    url: 'https://www.filmcompanion.in/fc-pro/download-the-script-of-masaan',
    exercise: 'Underline lines that mean something else; list what each character want costs.',
  },
  {
    id: 'res_article15',
    category: 'Dialogue & Character',
    title: 'Article 15 Screenplay (Film Companion)',
    language: 'Hindi / English',
    cost: 'Free (check access)',
    duration: '3h total',
    url: 'https://www.filmcompanion.in/companion-zone/download-the-script-of-article-15',
    exercise: 'Chart how information is withheld and how each scene ends.',
  },
  {
    id: 'res_tumbbad',
    category: 'Dialogue & Character',
    title: 'Tumbbad Screenplay (Film Companion)',
    language: 'Hindi / English',
    cost: 'Free (check access)',
    duration: '3h total',
    url: 'https://www.filmcompanion.in/companion-zone/download-the-script-of-tumbbad',
    exercise: 'Mark visual sentences that direct the eye without camera jargon.',
  },
  {
    id: 'res_rajabali',
    category: 'Dialogue & Character',
    title: 'Anjum Rajabali on Scriptwriting & SWA',
    language: 'Hindi / English',
    cost: 'Free',
    duration: '30m',
    url: 'https://www.youtube.com/watch?v=xBKQRsuLWL4',
    exercise: 'Note one character principle and test it on a 2-page dialogue scene.',
  },
  {
    id: 'res_hindi_masterclass',
    category: 'Dialogue & Character',
    title: 'Screenwriting Masterclass & Format in Hindi',
    language: 'Hindi',
    cost: 'Free',
    duration: '18m',
    url: 'https://www.youtube.com/watch?v=laZa_FdIgpc',
    exercise: 'Rewrite 1 RASM/FYEO scene with subtext, playable tactics & clean sluglines.',
  },
  {
    id: 'res_karnad_tendulkar',
    category: 'Directing & Staging',
    title: 'Girish Karnad (Hayavadana) & Vijay Tendulkar (Ghashiram Kotwal)',
    language: 'English / Translations',
    cost: '₹0 (Borrow)',
    duration: '4h',
    exercise: 'Study how framing reorders story and where music/chorus carries political plot.',
  },
  {
    id: 'res_weston',
    category: 'Directing & Staging',
    title: 'Judith Weston — Directing Actors',
    language: 'English',
    cost: '₹0 (Borrow)',
    duration: '4h',
    exercise: 'Replace every result note ("be angry") with a playable action verb per scene.',
  },
  {
    id: 'res_lumet_mamet',
    category: 'Directing & Staging',
    title: 'Sidney Lumet (Making Movies) & David Mamet (On Directing Film)',
    language: 'English',
    cost: '₹0 (Borrow)',
    duration: '6h',
    exercise: 'Board one scene with zero dialogue and write why each scene earns its lens & pace.',
  },
  {
    id: 'res_hindi_blocking',
    category: 'Directing & Staging',
    title: 'Blocking, Staging & Camera Angles in Hindi',
    language: 'Hindi',
    cost: 'Free',
    duration: '17m',
    url: 'https://www.youtube.com/watch?v=OtyWF57h_I0',
    exercise: 'Draw a top-down blocking & 6-shot coverage plan for one dramatic beat.',
  },
  {
    id: 'res_resolve',
    category: 'Editing & Sound',
    title: 'Blackmagic DaVinci Resolve Official Training & Live Seminars',
    language: 'English (pair w/ Hindi Udemy)',
    cost: 'Free',
    duration: '2–6h',
    url: 'https://www.blackmagicdesign.com/products/davinciresolve/training',
    exercise: 'Sync sound and cut 90 seconds twice (performance-led vs rhythm-led); learn Fairlight cleanup.',
  },
  {
    id: 'res_murch',
    category: 'Editing & Sound',
    title: 'Walter Murch — In the Blink of an Eye',
    language: 'English',
    cost: '₹0 (Borrow)',
    duration: '3h',
    exercise: 'Rank what each cut serves (Emotion, Story, Rhythm, Eye-trace, 2D/3D space).',
  },
  {
    id: 'res_sound',
    category: 'Editing & Sound',
    title: 'Creative Hut Location Sound & Fairlight Audio Guide',
    language: 'English / Hindi',
    cost: 'Free',
    duration: '45m',
    url: 'https://creativehut.org/library/location-sound-recording/',
    exercise: 'Record 30s room tone & dialogue in a noisy location; compare two mic positions.',
  },
  {
    id: 'res_rabiger_papers',
    category: 'Production & Legal',
    title: 'Michael Rabiger (Directing) & SlateToWrap Indian Templates',
    language: 'English',
    cost: '₹0 (Borrow / Free)',
    duration: '4h',
    url: 'https://slatetowrap.com/tools/',
    exercise: 'Build a complete scene breakdown, call sheet, budget, and release template.',
  },
  {
    id: 'res_copyright_swa',
    category: 'Production & Legal',
    title: 'Indian Copyright Act Sec. 14 & SWA Script Registration Guide',
    language: 'English',
    cost: 'Free',
    duration: '35m',
    url: 'https://swaindia.org/pdf/script-registration.pdf',
    exercise: 'Complete FYEO derivation matrix; never mistake SWA registration for third-party licensing.',
  },
  {
    id: 'res_screen_slate',
    category: 'Screen & Theatre Study',
    title: 'Screen Study: Gully Boy, Dharavi, Kaala, Fandry, Court, Titli, Sairat, Haider, Whiplash, La La Land, Paatal Lok, Kohrra',
    language: 'Hindi / Marathi / Tamil / English',
    cost: '₹0 extra',
    duration: '1–2.5h each',
    exercise: '1 scene, 3 observations, 1 translation into your script, 1 deliberate departure.',
  },
];

export const COLD_EMAIL_TEMPLATE = `Subject: Student writer-director in Pune, one question about [their work]

Hello [Name], I [exact verified credit] on [work]. [One specific craft choice in their work] changed how I approach [problem]. My one question: [specific question]. A two-minute sample is here: [link]. No pressure to reply.`;
