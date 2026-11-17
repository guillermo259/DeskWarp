import { useCallback, useEffect, useRef, useState } from 'react';
import { deleteWebApp, listWebApps, saveWebApp } from '@/api';
import type { WebAppConfig, WebAppInput } from '@/types';
import { errorMessage } from '@/utils';

function sortApps(apps: WebAppConfig[]): WebAppConfig[] {
  return [...apps].sort((left, right) => right.updatedAt - left.updatedAt);
}

export function useWebApps() {
  const [apps, setApps] = useState<WebAppConfig[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const mountedRef = useRef(true);

  const reload = useCallback(async () => {
    setLoading(true);
    try {
      const data = await listWebApps();
      if (mountedRef.current) {
        setApps(sortApps(data));
        setError(null);
      }
    } catch (cause) {
      if (mountedRef.current) {
        setError(errorMessage(cause, 'No se pudieron cargar las aplicaciones.'));
      }
    } finally {
      if (mountedRef.current) {
        setLoading(false);
      }
    }
  }, []);

  useEffect(() => {
    mountedRef.current = true;
    void reload();
    return () => {
      mountedRef.current = false;
    };
  }, [reload]);

  const createOrUpdate = useCallback(async (input: WebAppInput): Promise<WebAppConfig> => {
    const saved = await saveWebApp(input);
    setApps((previous) => {
      const exists = previous.some((app) => app.id === saved.id);
      const next = exists
        ? previous.map((app) => (app.id === saved.id ? saved : app))
        : [saved, ...previous];
      return sortApps(next);
    });
    return saved;
  }, []);

  const remove = useCallback(async (id: string): Promise<void> => {
    await deleteWebApp(id);
    setApps((previous) => previous.filter((app) => app.id !== id));
  }, []);

  return { apps, loading, error, reload, createOrUpdate, remove };
}
