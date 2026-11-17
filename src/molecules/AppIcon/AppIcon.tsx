import { convertFileSrc } from '@tauri-apps/api/core';
import { useEffect, useState } from 'react';
import { cn, monogramOf } from '@/utils';

interface AppIconProps {
  name: string;
  iconPath?: string | null;
  remoteSrc?: string | null;
  size?: number;
  className?: string;
}

export function AppIcon({
  name,
  iconPath,
  remoteSrc,
  size = 44,
  className,
}: AppIconProps) {
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    setFailed(false);
  }, [iconPath, remoteSrc]);

  let source: string | null = null;
  if (!failed) {
    if (iconPath) {
      try {
        source = convertFileSrc(iconPath);
      } catch {
        source = null;
      }
    }
    if (!source && remoteSrc) {
      source = remoteSrc;
    }
  }

  return (
    <div
      className={cn(
        'flex shrink-0 items-center justify-center overflow-hidden border border-line bg-elevated',
        className,
      )}
      style={{
        width: size,
        height: size,
        borderRadius: Math.max(6, Math.round(size * 0.22)),
      }}
    >
      {source ? (
        <img
          src={source}
          alt=""
          draggable={false}
          loading="lazy"
          onError={() => setFailed(true)}
          className="h-full w-full object-contain p-0.5"
        />
      ) : (
        <span
          className="select-none font-semibold text-muted"
          style={{ fontSize: Math.max(11, Math.round(size * 0.34)) }}
          aria-hidden="true"
        >
          {monogramOf(name)}
        </span>
      )}
    </div>
  );
}
