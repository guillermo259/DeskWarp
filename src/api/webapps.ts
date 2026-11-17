import { invoke } from '@tauri-apps/api/core';
import type { WebAppConfig, WebAppInput } from '@/types';

export function listWebApps(): Promise<WebAppConfig[]> {
  return invoke<WebAppConfig[]>('list_webapps');
}

export function saveWebApp(input: WebAppInput): Promise<WebAppConfig> {
  return invoke<WebAppConfig>('save_webapp', { input });
}

export function deleteWebApp(id: string): Promise<void> {
  return invoke('delete_webapp', { id });
}

export function launchWebApp(id: string): Promise<void> {
  return invoke('launch_webapp', { id });
}

export function importIcon(sourcePath: string, token: string): Promise<string> {
  return invoke<string>('import_icon', { sourcePath, token });
}

export function createShortcut(id: string): Promise<string> {
  return invoke<string>('create_desktop_shortcut', { id });
}

export function openDataDir(): Promise<void> {
  return invoke('open_data_dir');
}
