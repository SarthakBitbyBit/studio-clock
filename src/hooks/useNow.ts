import { useEffect, useState } from 'react';

/** Returns current epoch ms, ticking rapidly while `fast` is true (active timer) or every 30s otherwise. */
export function useNow(fast: boolean): number {
  const [now, setNow] = useState(() => Date.now());

  useEffect(() => {
    setNow(Date.now());
    const intervalMs = fast ? 250 : 30000;
    const id = window.setInterval(() => {
      setNow(Date.now());
    }, intervalMs);
    return () => window.clearInterval(id);
  }, [fast]);

  return now;
}
