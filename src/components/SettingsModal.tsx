import { useEffect, useRef, useState, type ChangeEvent, type FormEvent } from 'react';
import type { User } from 'firebase/auth';
import { Download, LogIn, LogOut, RefreshCw, Upload } from 'lucide-react';
import { DEPARTMENTS } from '../constants';
import { parseBackupJson } from '../lib/storage';
import type {
  DepartmentTargets,
  StudioBackupPayload,
  StudioSettings,
} from '../types';
import { Modal } from './Modal';

interface SettingsModalProps {
  open: boolean;
  settings: StudioSettings;
  user: User | null;
  isFirebaseConfigured: boolean;
  localDraftCount: number;
  onClose: () => void;
  onSaveSettings: (partial: Partial<StudioSettings>) => Promise<void> | void;
  onExportBackup: () => void;
  onImportBackup: (payload: StudioBackupPayload, mode: 'merge' | 'replace') => Promise<void>;
  onSignIn: () => Promise<void>;
  onSignOut: () => Promise<void>;
  onImportLocalToCloud: () => Promise<void>;
}

export function SettingsModal({
  open,
  settings,
  user,
  isFirebaseConfigured,
  localDraftCount,
  onClose,
  onSaveSettings,
  onExportBackup,
  onImportBackup,
  onSignIn,
  onSignOut,
  onImportLocalToCloud,
}: SettingsModalProps) {
  const fileRef = useRef<HTMLInputElement>(null);
  const [goalStr, setGoalStr] = useState(String(settings.weeklyGoalHours));
  const [targets, setTargets] = useState<DepartmentTargets>(settings.departmentTargets);
  const [saving, setSaving] = useState(false);
  const [statusMsg, setStatusMsg] = useState<string | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [pendingImport, setPendingImport] = useState<StudioBackupPayload | null>(null);

  useEffect(() => {
    if (open) {
      setGoalStr(String(settings.weeklyGoalHours));
      setTargets({ ...settings.departmentTargets });
      setStatusMsg(null);
      setErrorMsg(null);
      setPendingImport(null);
      setSaving(false);
    }
    // Reset form only when modal opens
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  const targetSum = Math.round(
    (targets.writers_room +
      targets.directors_chair +
      targets.actors_gym +
      targets.production_hustle) *
      10,
  ) / 10;

  const handleSave = async (e: FormEvent) => {
    e.preventDefault();
    if (saving) return;
    const goal = Number(goalStr);
    if (!Number.isFinite(goal) || goal < 0.5 || goal > 168) {
      setErrorMsg('Weekly hour goal must be between 0.5 and 168 hours.');
      return;
    }
    setSaving(true);
    setErrorMsg(null);
    try {
      await onSaveSettings({
        weeklyGoalHours: Math.round(goal * 10) / 10,
        departmentTargets: targets,
      });
      setStatusMsg('Preferences saved.');
    } catch {
      setErrorMsg('Could not save preferences.');
    } finally {
      setSaving(false);
    }
  };

  const handleFileSelected = async (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = '';
    if (!file) return;
    setErrorMsg(null);
    setStatusMsg(null);
    try {
      const text = await file.text();
      const payload = parseBackupJson(text);
      setPendingImport(payload);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : 'Failed to read backup file.');
    }
  };

  const confirmImport = async (mode: 'merge' | 'replace') => {
    if (!pendingImport) return;
    setSaving(true);
    setErrorMsg(null);
    try {
      await onImportBackup(pendingImport, mode);
      setStatusMsg(
        mode === 'merge'
          ? `Merged ${pendingImport.shifts.length} shifts from backup.`
          : `Restored ${pendingImport.shifts.length} shifts from backup.`,
      );
      setPendingImport(null);
    } catch {
      setErrorMsg('Backup import failed.');
    } finally {
      setSaving(false);
    }
  };

  return (
    <Modal
      open={open}
      onClose={onClose}
      title="Settings"
      subtitle="Weekly targets, JSON backups, and cross-device sync."
      maxWidthClass="max-w-lg"
    >
      <div className="space-y-6">
        <form onSubmit={handleSave} className="space-y-4">
          <div>
            <label
              htmlFor="settings-goal"
              className="mb-1.5 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]"
            >
              Weekly Hour Goal
            </label>
            <div className="flex items-center gap-2.5">
              <input
                id="settings-goal"
                type="number"
                step="0.5"
                min="0.5"
                max="168"
                inputMode="decimal"
                value={goalStr}
                onChange={(e) => setGoalStr(e.target.value)}
                className="oled-input tabular-nums max-w-[140px] text-[17px] font-semibold"
              />
              <span className="text-[14px] text-[#8E8E93]">hrs / week</span>
            </div>
          </div>

          <div>
            <div className="mb-2 flex items-center justify-between">
              <span className="text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
                Department Targets
              </span>
              <span
                className={`tabular-nums text-[12px] font-medium ${
                  targetSum === 100 ? 'text-white' : 'text-[#AEAEB2]'
                }`}
              >
                Total: {targetSum}%
              </span>
            </div>
            <div className="grid grid-cols-2 gap-2.5">
              {DEPARTMENTS.map((dept) => (
                <div
                  key={dept.id}
                  className="rounded-2xl border border-white/[0.06] bg-[#111114] px-3.5 py-2.5"
                >
                  <label
                    htmlFor={`target-${dept.id}`}
                    className="block truncate text-[12px] text-[#8E8E93]"
                  >
                    {dept.name}
                  </label>
                  <div className="mt-1 flex items-center gap-1.5">
                    <input
                      id={`target-${dept.id}`}
                      type="number"
                      min={0}
                      max={100}
                      step={1}
                      inputMode="numeric"
                      value={targets[dept.id]}
                      onChange={(e) => {
                        const raw = Number(e.target.value);
                        setTargets((prev) => ({
                          ...prev,
                          [dept.id]: Number.isFinite(raw) ? Math.min(100, Math.max(0, raw)) : 0,
                        }));
                      }}
                      className="tabular-nums w-full bg-transparent text-[17px] font-semibold text-white focus:outline-none"
                    />
                    <span className="text-[13px] text-[#8E8E93]">%</span>
                  </div>
                </div>
              ))}
            </div>
            {targetSum !== 100 && (
              <p className="mt-1.5 text-[11.5px] text-[#8E8E93]">
                Tip: Targets work best when they add up to 100% (currently {targetSum}%).
              </p>
            )}
          </div>

          <div className="flex justify-end">
            <button type="submit" disabled={saving} className="oled-btn-primary">
              {saving ? 'Saving…' : 'Save Targets'}
            </button>
          </div>
        </form>

        {/* Backups */}
        <div className="border-t border-white/[0.06] pt-5">
          <span className="mb-3 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            Backup & Restore
          </span>
          <div className="grid grid-cols-2 gap-2.5">
            <button
              type="button"
              onClick={() => {
                onExportBackup();
                setStatusMsg('Backup JSON downloaded.');
              }}
              className="oled-btn-secondary w-full"
            >
              <Download className="h-4 w-4" />
              Export JSON
            </button>
            <button
              type="button"
              onClick={() => fileRef.current?.click()}
              className="oled-btn-secondary w-full"
            >
              <Upload className="h-4 w-4" />
              Import JSON
            </button>
            <input
              ref={fileRef}
              type="file"
              accept="application/json,.json"
              className="hidden"
              onChange={(e) => void handleFileSelected(e)}
            />
          </div>

          {pendingImport && (
            <div className="mt-3 rounded-2xl border border-white/[0.12] bg-[#111114] p-3.5">
              <p className="text-[13px] text-white">
                Loaded backup: <span className="tabular-nums font-semibold">{pendingImport.shifts.length}</span> shifts,{' '}
                <span className="tabular-nums font-semibold">{pendingImport.reviews.length}</span> reviews,{' '}
                <span className="tabular-nums font-semibold">{pendingImport.customMetrics.length}</span> counters.
              </p>
              <div className="mt-3 flex flex-wrap gap-2">
                <button
                  type="button"
                  disabled={saving}
                  onClick={() => void confirmImport('merge')}
                  className="oled-btn-primary py-1.5 text-[12.5px]"
                >
                  Merge
                </button>
                <button
                  type="button"
                  disabled={saving}
                  onClick={() => void confirmImport('replace')}
                  className="oled-btn-secondary py-1.5 text-[12.5px]"
                >
                  Replace all
                </button>
                <button
                  type="button"
                  onClick={() => setPendingImport(null)}
                  className="oled-btn-ghost py-1.5 text-[12.5px]"
                >
                  Cancel
                </button>
              </div>
            </div>
          )}
        </div>

        {/* Account & Sync */}
        <div className="border-t border-white/[0.06] pt-5">
          <span className="mb-3 block text-[12px] font-medium uppercase tracking-[0.06em] text-[#8E8E93]">
            Cloud Sync
          </span>

          {user ? (
            <div className="space-y-3">
              <div className="flex items-center justify-between gap-3 rounded-2xl border border-white/[0.06] bg-[#111114] px-4 py-3">
                <div className="min-w-0">
                  <div className="truncate text-[14px] font-semibold text-white">
                    {user.displayName || 'Google Account'}
                  </div>
                  <div className="truncate text-[12.5px] text-[#8E8E93]">{user.email}</div>
                </div>
                <button
                  type="button"
                  onClick={async () => {
                    await onSignOut();
                    onClose();
                  }}
                  className="oled-btn-secondary shrink-0 px-3.5 py-2 text-[12.5px]"
                >
                  <LogOut className="h-3.5 w-3.5" />
                  Sign Out
                </button>
              </div>

              {localDraftCount > 0 && (
                <button
                  type="button"
                  onClick={async () => {
                    setSaving(true);
                    try {
                      await onImportLocalToCloud();
                      setStatusMsg('Local offline entries synced to your account.');
                    } finally {
                      setSaving(false);
                    }
                  }}
                  className="oled-btn-secondary w-full text-[13px]"
                >
                  <RefreshCw className="h-3.5 w-3.5" />
                  Merge {localDraftCount} local device item{localDraftCount === 1 ? '' : 's'} into account
                </button>
              )}
            </div>
          ) : isFirebaseConfigured ? (
            <div className="flex items-center justify-between gap-3 rounded-2xl border border-white/[0.06] bg-[#111114] px-4 py-3">
              <div className="min-w-0">
                <div className="text-[14px] font-semibold text-white">Local-only mode</div>
                <div className="text-[12.5px] text-[#8E8E93]">
                  Sign in with Google to sync across laptop and phone.
                </div>
              </div>
              <button
                type="button"
                onClick={async () => {
                  try {
                    await onSignIn();
                    onClose();
                  } catch (err) {
                    setErrorMsg(err instanceof Error ? err.message : 'Sign-in failed.');
                  }
                }}
                className="oled-btn-primary shrink-0 px-3.5 py-2 text-[12.5px]"
              >
                <LogIn className="h-3.5 w-3.5" />
                Sign In
              </button>
            </div>
          ) : (
            <div className="rounded-2xl border border-white/[0.06] bg-[#111114] px-4 py-3 text-[12.5px] leading-relaxed text-[#8E8E93]">
              Running offline in local browser storage. Copy <code className="text-[#D1D1D6]">.env.example</code> to{' '}
              <code className="text-[#D1D1D6]">.env</code> with your Firebase Web App keys to enable Google Sign-In and cross-device Firestore sync.
            </div>
          )}
        </div>

        {(statusMsg || errorMsg) && (
          <p
            role="status"
            className={`rounded-2xl border px-3.5 py-2.5 text-[13px] ${
              errorMsg
                ? 'border-white/25 bg-white/[0.08] text-white'
                : 'border-white/[0.08] bg-[#111114] text-[#D1D1D6]'
            }`}
          >
            {errorMsg ?? statusMsg}
          </p>
        )}
      </div>
    </Modal>
  );
}
