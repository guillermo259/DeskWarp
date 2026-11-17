import { useEffect, useRef } from 'react';

export interface Hotkey {
  key: string;
  mod?: boolean;
  shift?: boolean;
  handler: () => void;
}

export function useHotkeys(hotkeys: Hotkey[]) {
  const hotkeysRef = useRef(hotkeys);
  hotkeysRef.current = hotkeys;

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey;
      for (const hotkey of hotkeysRef.current) {
        if (event.key.toLowerCase() !== hotkey.key.toLowerCase()) {
          continue;
        }
        if ((hotkey.mod ?? false) !== mod) {
          continue;
        }
        if ((hotkey.shift ?? false) !== event.shiftKey) {
          continue;
        }
        event.preventDefault();
        hotkey.handler();
        return;
      }
    };

    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, []);
}
