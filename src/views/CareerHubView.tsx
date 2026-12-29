import { useMemo, useState, type FormEvent } from 'react';
import {
  Check,
  Copy,
  ExternalLink,
  Plus,
  Trash2,
} from 'lucide-react';
import { MONTHLY_BUDGET_CAP_INR } from '../constants';
import {
  COLD_EMAIL_TEMPLATE,
  LEARNING_RESOURCES_SEED,
  OPPORTUNITIES_SEED,
  PROJECTS_BRIEF,
} from '../data/careerHubData';
import { toDateKey } from '../lib/date';
import { summarizeMonthFinance } from '../lib/roadmapEngine';
import type {
  FinanceEntry,
  NetworkContact,
  OpportunityRecord,
  OpportunityStage,
  ProjectTag,
  StudioDataSnapshot,
} from '../types';

type HubSection = 'projects' | 'opportunities' | 'learning' | 'network' | 'finance';

interface CareerHubViewProps {
  data: StudioDataSnapshot;
  nowMs: number;
  initialSection?: HubSection;
  onSaveOpportunityStatus: (
    id: string,
    status: OpportunityStage,
    notes: string,
  ) => Promise<void> | void;
  onToggleResource: (resourceId: string) => Promise<void> | void;
  onSaveContact: (
    input: Omit<NetworkContact, 'id' | 'createdAt' | 'updatedAt'> & { id?: string },
  ) => Promise<void> | void;
  onDeleteContact: (contactId: string) => Promise<void> | void;
  onSaveFinanceEntry: (input: {
    id?: string;
    dateKey: string;
    projectTag: ProjectTag;
    description: string;
    amountInr: number;
    type: 'expense' | 'income';
  }) => Promise<void> | void;
  onDeleteFinanceEntry: (entryId: string) => Promise<void> | void;
}

const SECTIONS: Array<{ id: HubSection; label: string }> = [
  { id: 'projects', label: 'Projects & Rights' },
  { id: 'opportunities', label: 'Festivals & Labs' },
  { id: 'learning', label: 'Learning' },
  { id: 'network', label: 'Network CRM' },
  { id: 'finance', label: 'Finance ₹' },
];

const PROJECT_TAGS: ProjectTag[] = [
  'IFP',
  'RASM',
  'FYEO',
  'PORTFOLIO',
  'FEATURE',
  'OTT',
  'CRAFT',
  'ADMIN',
];

export function CareerHubView({
  data,
  nowMs,
  initialSection = 'projects',
  onSaveOpportunityStatus,
  onToggleResource,
  onSaveContact,
  onDeleteContact,
  onSaveFinanceEntry,
  onDeleteFinanceEntry,
}: CareerHubViewProps) {
  const [section, setSection] = useState<HubSection>(initialSection);
  const [copiedEmail, setCopiedEmail] = useState(false);

  // Network CRM state
  const [cName, setCName] = useState('');
  const [cRole, setCRole] = useState('');
  const [cHow, setCHow] = useState('');
  const [cSent, setCSent] = useState('');
  const [cStatus, setCStatus] = useState<NetworkContact['replyStatus']>('waiting');
  const [cFollowUp, setCFollowUp] = useState('');

  // Finance Ledger state
  const [fDate, setFDate] = useState(() => toDateKey(nowMs));
  const [fTag, setFTag] = useState<ProjectTag>('RASM');
  const [fDesc, setFDesc] = useState('');
  const [fAmt, setFAmt] = useState('');
  const [fType, setFType] = useState<'expense' | 'income'>('expense');

  const currentMonthKey = toDateKey(nowMs).slice(0, 7);
  const monthFin = useMemo(
    () => summarizeMonthFinance(data.financeEntries, currentMonthKey),
    [data.financeEntries, currentMonthKey],
  );
  const allTimeFin = useMemo(() => {
    let expense = 0;
    let income = 0;
    for (const e of data.financeEntries) {
      if (e.type === 'expense') expense += e.amountInr;
      else income += e.amountInr;
    }
    return { expense, income };
  }, [data.financeEntries]);

  const monthSpendPct = Math.min(
    100,
    Math.round((monthFin.expenseInr / MONTHLY_BUDGET_CAP_INR) * 100),
  );

  const handleAddContact = async (e: FormEvent) => {
    e.preventDefault();
    if (!cName.trim()) return;
    await onSaveContact({
      name: cName,
      role: cRole,
      howKnown: cHow,
      lastContactDate: toDateKey(nowMs),
      whatSent: cSent,
      replyStatus: cStatus,
      nextFollowUpDate: cFollowUp,
      notes: '',
    });
    setCName('');
    setCRole('');
    setCHow('');
    setCSent('');
    setCFollowUp('');
  };

  const handleAddFinance = async (e: FormEvent) => {
    e.preventDefault();
    const amt = Number(fAmt);
    if (!fDesc.trim() || !Number.isFinite(amt) || amt <= 0) return;
    await onSaveFinanceEntry({
      dateKey: fDate || toDateKey(nowMs),
      projectTag: fTag,
      description: fDesc,
      amountInr: amt,
      type: fType,
    });
    setFDesc('');
    setFAmt('');
  };

  const completedResSet = new Set(data.completedResourceIds);

  return (
    <div className="space-y-4">
      {/* Sub-tab Pills */}
      <div className="flex flex-wrap gap-1.5">
        {SECTIONS.map((s) => (
          <button
            key={s.id}
            type="button"
            onClick={() => setSection(s.id)}
            className={`rounded-full px-3.5 py-1.5 text-[12.5px] font-semibold transition-colors ${
              section === s.id
                ? 'bg-white text-[#060608]'
                : 'border border-white/[0.08] bg-[#121216] text-[#8E8E93] hover:text-white'
            }`}
          >
            {s.label}
          </button>
        ))}
      </div>

      {/* 1. Projects & Rights */}
      {section === 'projects' && (
        <div className="space-y-3">
          {PROJECTS_BRIEF.map((proj) => (
            <article key={proj.id} className="bento-card p-5">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <span className="rounded-md bg-white px-2 py-0.5 text-[11px] font-bold text-[#060608]">
                    {proj.id}
                  </span>
                  <h3 className="text-[16px] font-bold text-white">{proj.title}</h3>
                </div>
                <span className="text-[12px] text-[#8E8E93]">{proj.role}</span>
              </div>
              <p className="mt-2 text-[13px] text-[#D1D1D6]">{proj.status}</p>
              <div className="mt-3 grid grid-cols-1 gap-2.5 text-[12.5px] sm:grid-cols-2">
                <div className="rounded-xl border border-white/[0.06] bg-[#101014] p-3">
                  <div className="text-[10.5px] font-semibold uppercase tracking-wider text-[#8E8E93]">
                    Target Milestone
                  </div>
                  <p className="mt-1 text-white">{proj.targetMilestone}</p>
                </div>
                <div className="rounded-xl border border-white/[0.06] bg-[#101014] p-3">
                  <div className="text-[10.5px] font-semibold uppercase tracking-wider text-[#8E8E93]">
                    Critical Rights / Gate Check
                  </div>
                  <p className="mt-1 text-[#D1D1D6]">{proj.criticalCheck}</p>
                </div>
              </div>
              <ul className="mt-3 space-y-1 text-[12px] text-[#8E8E93]">
                {proj.rules.map((r, i) => (
                  <li key={i}>• {r}</li>
                ))}
              </ul>
            </article>
          ))}
        </div>
      )}

      {/* 2. Opportunities & Festivals */}
      {section === 'opportunities' && (
        <div className="space-y-3">
          {OPPORTUNITIES_SEED.map((opp) => {
            const rec: OpportunityRecord = data.opportunityRecords[opp.id] ?? {
              id: opp.id,
              status: 'watching',
              notes: '',
              updatedAt: 0,
            };
            return (
              <article key={opp.id} className="bento-card p-5">
                <div className="flex flex-wrap items-start justify-between gap-3">
                  <div className="min-w-0 flex-1">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="rounded-md bg-white/[0.1] px-2 py-0.5 text-[10.5px] font-bold text-white">
                        {opp.projectTag}
                      </span>
                      <span className="text-[11.5px] font-semibold text-[#D1D1D6]">
                        Fit {opp.fit}
                      </span>
                      <span className="text-[11.5px] text-[#8E8E93]">· {opp.statusSummary}</span>
                    </div>
                    <h3 className="mt-1.5 text-[15.5px] font-bold text-white">{opp.name}</h3>
                  </div>

                  <select
                    value={rec.status}
                    onChange={(e) =>
                      void onSaveOpportunityStatus(
                        opp.id,
                        e.target.value as OpportunityStage,
                        rec.notes,
                      )
                    }
                    className="rounded-xl border border-white/[0.1] bg-[#141418] px-3 py-1.5 text-[12px] font-semibold text-white"
                  >
                    <option value="watching">Watching</option>
                    <option value="prepping">Prepping</option>
                    <option value="submitted">Submitted</option>
                    <option value="selected">Selected</option>
                    <option value="skipped">Skipped</option>
                  </select>
                </div>

                <div className="mt-2.5 flex flex-wrap gap-x-4 gap-y-1 text-[12px] text-[#8E8E93]">
                  <span>Deadline: <strong className="text-[#D1D1D6]">{opp.deadlineLabel}</strong></span>
                  <span>Event: {opp.eventWindow}</span>
                  <span>Cost: {opp.costLabel}</span>
                </div>
                <p className="mt-2 text-[12.5px] text-[#AEAEB2]">{opp.rulesSummary}</p>
                <p className="mt-1 text-[12px] text-[#8E8E93]">
                  <strong className="text-[#D1D1D6]">Next:</strong> {opp.nextAction}
                </p>

                <div className="mt-3 flex flex-wrap items-center justify-between gap-2">
                  <a
                    href={opp.url}
                    target="_blank"
                    rel="noopener noreferrer"
                    className="inline-flex items-center gap-1 text-[12px] font-medium text-white underline decoration-white/30 underline-offset-4"
                  >
                    Official page
                    <ExternalLink className="h-3 w-3" />
                  </a>
                </div>
              </article>
            );
          })}
        </div>
      )}

      {/* 3. Learning Library */}
      {section === 'learning' && (
        <div className="space-y-3">
          <div className="bento-card p-4 text-[12.5px] text-[#AEAEB2]">
            <strong className="text-white">Study rule:</strong> 1 scene → 3 observations → 1 translation into your script → 1 deliberate departure. ({data.completedResourceIds.length}/{LEARNING_RESOURCES_SEED.length} completed)
          </div>

          {LEARNING_RESOURCES_SEED.map((res) => {
            const done = completedResSet.has(res.id);
            return (
              <article key={res.id} className="bento-card flex items-start justify-between gap-3 p-4 sm:p-5">
                <div className="flex min-w-0 flex-1 items-start gap-3">
                  <button
                    type="button"
                    onClick={() => void onToggleResource(res.id)}
                    aria-label={`Mark ${res.title} completed`}
                    className={`mt-0.5 flex h-5 w-5 shrink-0 items-center justify-center rounded-full border transition-colors ${
                      done
                        ? 'border-white bg-white text-[#060608]'
                        : 'border-white/25 text-transparent hover:border-white'
                    }`}
                  >
                    <Check className="h-3 w-3" strokeWidth={2.5} />
                  </button>
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-1.5 text-[11px] text-[#8E8E93]">
                      <span className="font-semibold text-[#D1D1D6]">{res.category}</span>
                      <span>·</span>
                      <span>{res.language}</span>
                      <span>·</span>
                      <span>{res.cost}</span>
                      <span>·</span>
                      <span>{res.duration}</span>
                    </div>
                    <h3 className={`mt-1 text-[14.5px] font-semibold ${done ? 'text-[#6E6E73] line-through' : 'text-white'}`}>
                      {res.title}
                    </h3>
                    <p className="mt-1 text-[12.5px] text-[#8E8E93]">
                      Exercise: <span className="text-[#C7C7CC]">{res.exercise}</span>
                    </p>
                    {res.url && (
                      <a
                        href={res.url}
                        target="_blank"
                        rel="noopener noreferrer"
                        className="mt-1.5 inline-flex items-center gap-1 text-[12px] text-white underline decoration-white/30 underline-offset-4"
                      >
                        Open resource
                        <ExternalLink className="h-3 w-3" />
                      </a>
                    )}
                  </div>
                </div>
              </article>
            );
          })}
        </div>
      )}

      {/* 4. Network CRM */}
      {section === 'network' && (
        <div className="space-y-4">
          <section className="bento-card p-5">
            <div className="flex items-center justify-between gap-2">
              <h3 className="text-[15px] font-bold text-white">Cold Outreach Template</h3>
              <button
                type="button"
                onClick={() => {
                  void navigator.clipboard?.writeText(COLD_EMAIL_TEMPLATE);
                  setCopiedEmail(true);
                  setTimeout(() => setCopiedEmail(false), 1800);
                }}
                className="oled-btn-secondary px-3 py-1.5 text-[12px]"
              >
                <Copy className="h-3.5 w-3.5" />
                {copiedEmail ? 'Copied' : 'Copy'}
              </button>
            </div>
            <pre className="mt-2.5 whitespace-pre-wrap rounded-xl border border-white/[0.06] bg-[#101014] p-3 font-sans text-[12.5px] text-[#D1D1D6]">
              {COLD_EMAIL_TEMPLATE}
            </pre>
            <p className="mt-2 text-[11.5px] text-[#8E8E93]">
              Follow up once after 10–14 days, then stop. Target: 1 high-trust outreach per month (#1–#24).
            </p>
          </section>

          <form onSubmit={handleAddContact} className="bento-card space-y-3 p-5">
            <h3 className="text-[15px] font-bold text-white">Log New Relationship</h3>
            <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2">
              <input
                type="text"
                required
                placeholder="Name (e.g., Rajanya Purohit)"
                value={cName}
                onChange={(e) => setCName(e.target.value)}
                className="oled-input text-[13.5px]"
              />
              <input
                type="text"
                placeholder="Role / Company"
                value={cRole}
                onChange={(e) => setCRole(e.target.value)}
                className="oled-input text-[13.5px]"
              />
              <input
                type="text"
                placeholder="How known (MOSAIC, FirstCut, cold email)"
                value={cHow}
                onChange={(e) => setCHow(e.target.value)}
                className="oled-input text-[13.5px]"
              />
              <input
                type="text"
                placeholder="What you sent / asked"
                value={cSent}
                onChange={(e) => setCSent(e.target.value)}
                className="oled-input text-[13.5px]"
              />
              <select
                value={cStatus}
                onChange={(e) => setCStatus(e.target.value as NetworkContact['replyStatus'])}
                className="oled-input text-[13.5px]"
              >
                <option value="waiting">Waiting for reply</option>
                <option value="replied">Replied</option>
                <option value="meeting">Meeting / Call set</option>
                <option value="archived">Closed / Archived</option>
              </select>
              <input
                type="date"
                value={cFollowUp}
                onChange={(e) => setCFollowUp(e.target.value)}
                aria-label="Next follow-up date"
                className="oled-input text-[13.5px]"
              />
            </div>
            <div className="flex justify-end">
              <button type="submit" className="oled-btn-primary text-[13px]">
                <Plus className="h-4 w-4" />
                Add Contact
              </button>
            </div>
          </form>

          <div className="space-y-2.5">
            {data.networkContacts.length === 0 ? (
              <div className="bento-card p-6 text-center text-[13px] text-[#8E8E93]">
                No contacts logged yet. Week 2 targets Rajanya Purohit.
              </div>
            ) : (
              data.networkContacts.map((c) => (
                <div key={c.id} className="bento-card flex items-start justify-between gap-3 p-4">
                  <div className="min-w-0">
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-[14.5px] font-bold text-white">{c.name}</span>
                      {c.role && <span className="text-[12px] text-[#8E8E93]">{c.role}</span>}
                      <span className="rounded-md bg-white/[0.08] px-2 py-0.5 text-[10.5px] font-semibold uppercase text-white">
                        {c.replyStatus}
                      </span>
                    </div>
                    <p className="mt-1 text-[12px] text-[#AEAEB2]">
                      {c.howKnown ? `${c.howKnown} · ` : ''}{c.whatSent || 'Logged'}
                    </p>
                    <p className="mt-0.5 text-[11.5px] text-[#6E6E73]">
                      Last: {c.lastContactDate || '—'} {c.nextFollowUpDate ? `· Follow up: ${c.nextFollowUpDate}` : ''}
                    </p>
                  </div>
                  <button
                    type="button"
                    onClick={() => void onDeleteContact(c.id)}
                    aria-label={`Delete ${c.name}`}
                    className="oled-btn-ghost p-2"
                  >
                    <Trash2 className="h-4 w-4" />
                  </button>
                </div>
              ))
            )}
          </div>
        </div>
      )}

      {/* 5. Finance Ledger */}
      {section === 'finance' && (
        <div className="space-y-4">
          <div className="grid grid-cols-1 gap-3.5 sm:grid-cols-2">
            <div className="bento-card p-5">
              <div className="text-[11.5px] font-semibold uppercase tracking-wider text-[#8E8E93]">
                {currentMonthKey} Spend vs ₹1,000 Cap
              </div>
              <div className="mt-2 flex items-baseline gap-2">
                <span className="tabular-nums text-[34px] font-bold text-white">
                  ₹{monthFin.expenseInr.toLocaleString('en-IN')}
                </span>
                <span className="text-[14px] text-[#8E8E93]">
                  / ₹{MONTHLY_BUDGET_CAP_INR.toLocaleString('en-IN')}
                </span>
              </div>
              <div className="mt-3 h-2 overflow-hidden rounded-full bg-[#26262C]">
                <div
                  className="h-full rounded-full bg-white transition-[width]"
                  style={{ width: `${monthSpendPct}%` }}
                />
              </div>
            </div>

            <div className="bento-card p-5">
              <div className="text-[11.5px] font-semibold uppercase tracking-wider text-[#8E8E93]">
                2-Year Totals (2027–2028)
              </div>
              <div className="mt-2 flex items-baseline gap-4">
                <div>
                  <span className="tabular-nums text-[28px] font-bold text-white">
                    ₹{allTimeFin.expense.toLocaleString('en-IN')}
                  </span>
                  <div className="text-[11.5px] text-[#8E8E93]">Spent (₹24k cap)</div>
                </div>
                <div>
                  <span className="tabular-nums text-[28px] font-bold text-white">
                    ₹{allTimeFin.income.toLocaleString('en-IN')}
                  </span>
                  <div className="text-[11.5px] text-[#8E8E93]">Creative Income</div>
                </div>
              </div>
            </div>
          </div>

          <form onSubmit={handleAddFinance} className="bento-card space-y-3 p-5">
            <h3 className="text-[15px] font-bold text-white">Log Expense or Income</h3>
            <div className="grid grid-cols-2 gap-2.5 sm:grid-cols-5">
              <select
                value={fType}
                onChange={(e) => setFType(e.target.value as 'expense' | 'income')}
                className="oled-input text-[13px]"
              >
                <option value="expense">Expense</option>
                <option value="income">Income</option>
              </select>
              <select
                value={fTag}
                onChange={(e) => setFTag(e.target.value as ProjectTag)}
                className="oled-input text-[13px]"
              >
                {PROJECT_TAGS.map((tag) => (
                  <option key={tag} value={tag}>
                    {tag}
                  </option>
                ))}
              </select>
              <input
                type="date"
                value={fDate}
                onChange={(e) => setFDate(e.target.value)}
                className="oled-input text-[13px]"
              />
              <input
                type="number"
                required
                min={1}
                placeholder="₹ Amount"
                value={fAmt}
                onChange={(e) => setFAmt(e.target.value)}
                className="oled-input tabular-nums text-[13px]"
              />
              <input
                type="text"
                required
                placeholder="Description"
                value={fDesc}
                onChange={(e) => setFDesc(e.target.value)}
                className="oled-input col-span-2 text-[13px] sm:col-span-5"
              />
            </div>
            <div className="flex justify-end">
              <button type="submit" className="oled-btn-primary text-[13px]">
                <Plus className="h-4 w-4" />
                Log Entry
              </button>
            </div>
          </form>

          <div className="space-y-2">
            {data.financeEntries.map((entry: FinanceEntry) => (
              <div key={entry.id} className="bento-card flex items-center justify-between gap-3 px-4 py-3">
                <div className="min-w-0">
                  <div className="flex items-center gap-2 text-[12px]">
                    <span className="rounded bg-white/[0.08] px-1.5 py-0.5 font-semibold text-white">
                      {entry.projectTag}
                    </span>
                    <span className="text-[#8E8E93]">{entry.dateKey}</span>
                    <span className="text-[#6E6E73]">·</span>
                    <span className="uppercase text-[#AEAEB2]">{entry.type}</span>
                  </div>
                  <div className="mt-0.5 truncate text-[13.5px] font-medium text-white">
                    {entry.description}
                  </div>
                </div>
                <div className="flex items-center gap-2">
                  <span className="tabular-nums text-[15px] font-bold text-white">
                    {entry.type === 'income' ? '+' : '-'}₹{entry.amountInr.toLocaleString('en-IN')}
                  </span>
                  <button
                    type="button"
                    onClick={() => void onDeleteFinanceEntry(entry.id)}
                    aria-label="Delete finance entry"
                    className="oled-btn-ghost p-1.5"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
