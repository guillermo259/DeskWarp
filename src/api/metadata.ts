import { invoke } from '@tauri-apps/api/core';
import type { SiteMetadata } from '@/types';

export function fetchSiteMetadata(url: string): Promise<SiteMetadata> {
  return invoke<SiteMetadata>('fetch_site_metadata', { url });
}
