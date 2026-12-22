import { useState } from 'react';
import { LogIn } from 'lucide-react';

interface AuthGateScreenProps {
  authError: string | null;
  onSignIn: () => Promise<void>;
  onContinueLocally: () => void;
}

export function AuthGateScreen({
  authError,
  onSignIn,
  onContinueLocally,
}: AuthGateScreenProps) {
  const [busy, setBusy] = useState(false);

  const handleClick = async () => {
    if (busy) return;
    setBusy(true);
    try {
      await onSignIn();
    } catch {
      // Error surfaced via authError
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="flex min-h-[100dvh] items-center justify-center bg-[#060608] px-5 py-10">
      <div className="bento-card w-full max-w-sm p-8 text-center">
        <div className="mx-auto mb-6 flex h-16 w-16 items-center justify-center rounded-[20px] border border-white/[0.08] bg-[#131317]">
          <svg width="34" height="34" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <circle cx="12" cy="12" r="8.4" stroke="#2C2C30" strokeWidth="2.4" />
            <path
              d="M 12 3.6 A 8.4 8.4 0 1 1 4.2 15.2"
              stroke="#FFFFFF"
              strokeWidth="2.4"
              strokeLinecap="round"
            />
            <line x1="12" y1="12" x2="12" y2="7.5" stroke="#FFFFFF" strokeWidth="2" strokeLinecap="round" />
            <circle cx="12" cy="12" r="1.5" fill="#FFFFFF" />
          </svg>
        </div>

        <h1 className="text-[32px] font-extrabold tracking-[-0.03em] text-white">Studio</h1>
        <p className="mt-2 text-[14px] leading-relaxed text-[#8E8E93]">
          Offline-first shift clock for writing, directing, acting, and shipping Friday Locks.
        </p>

        {authError && (
          <p className="mt-4 rounded-2xl border border-white/[0.15] bg-white/[0.06] px-3.5 py-2.5 text-[12.5px] text-white">
            {authError}
          </p>
        )}

        <div className="mt-7 space-y-2.5">
          <button
            type="button"
            disabled={busy}
            onClick={() => void handleClick()}
            className="oled-btn-primary w-full py-3 text-[14.5px]"
          >
            <LogIn className="h-4 w-4" />
            {busy ? 'Signing in…' : 'Sign in with Google'}
          </button>

          <button
            type="button"
            onClick={onContinueLocally}
            className="oled-btn-ghost w-full py-2.5 text-[13px]"
          >
            Continue offline on this device
          </button>
        </div>
      </div>
    </div>
  );
}
