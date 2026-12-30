import { useCallback, useEffect, useState } from 'react';
import { getUpdateStatus, setUpdateNotices } from '@/api';
import type { UpdateStatus } from '@/types';

export function useUpdates() {
  const [status, setStatus] = useState<UpdateStatus | null>(null);
  const [checking, setChecking] = useState(false);
  const [dismissed, setDismissed] = useState(false);

  useEffect(() => {
    // La comprobación automática no molesta si falla: se reintenta más tarde.
    getUpdateStatus(false)
      .then(setStatus)
      .catch(() => {});
  }, []);

  const check = useCallback(async () => {
    setChecking(true);
    try {
      const next = await getUpdateStatus(true);
      setStatus(next);
      setDismissed(false);
      return next;
    } finally {
      setChecking(false);
    }
  }, []);

  const setNotices = useCallback(async (enabled: boolean) => {
    await setUpdateNotices(enabled);
    setStatus(await getUpdateStatus(false));
  }, []);

  const dismiss = useCallback(() => setDismissed(true), []);

  return {
    status,
    checking,
    available: dismissed ? null : (status?.available ?? null),
    check,
    setNotices,
    dismiss,
  };
}
