import { invoke } from '@tauri-apps/api/core';
import type { UpdateStatus } from '@/types';

export function getUpdateStatus(force: boolean): Promise<UpdateStatus> {
  return invoke<UpdateStatus>('update_status', { force });
}

export function setUpdateNotices(enabled: boolean): Promise<void> {
  return invoke('set_update_notices', { enabled });
}

export function openReleasePage(version: string): Promise<void> {
  return invoke('open_release_page', { version });
}
