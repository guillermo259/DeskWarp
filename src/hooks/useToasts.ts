import { useCallback, useEffect, useRef, useState } from 'react';
import type { ToastItem, ToastTone } from '@/types';

interface PushToast {
  tone: ToastTone;
  title: string;
  description?: string;
}

export function useToasts() {
  const [toasts, setToasts] = useState<ToastItem[]>([]);
  const timersRef = useRef<Map<number, number>>(new Map());

  const dismiss = useCallback((id: number) => {
    setToasts((previous) => previous.filter((toast) => toast.id !== id));
    const timer = timersRef.current.get(id);
    if (timer !== undefined) {
      window.clearTimeout(timer);
      timersRef.current.delete(id);
    }
  }, []);

  const push = useCallback(
    ({ tone, title, description }: PushToast) => {
      const id = Date.now() + Math.round(Math.random() * 1000);
      setToasts((previous) => [...previous, { id, tone, title, description }]);
      const timer = window.setTimeout(() => dismiss(id), 4500);
      timersRef.current.set(id, timer);
    },
    [dismiss],
  );

  useEffect(() => {
    const timers = timersRef.current;
    return () => {
      timers.forEach((timer) => window.clearTimeout(timer));
      timers.clear();
    };
  }, []);

  return { toasts, push, dismiss };
}
