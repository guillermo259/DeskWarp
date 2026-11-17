import { Toast } from '@/molecules';
import type { ToastItem } from '@/types';

interface ToastsRegionProps {
  toasts: ToastItem[];
  onDismiss: (id: number) => void;
}

export function ToastsRegion({ toasts, onDismiss }: ToastsRegionProps) {
  return (
    <div
      aria-live="polite"
      className="pointer-events-none fixed bottom-9 right-4 z-[60] flex w-[320px] flex-col gap-2"
    >
      {toasts.map((toast) => (
        <Toast key={toast.id} toast={toast} onDismiss={onDismiss} />
      ))}
    </div>
  );
}
