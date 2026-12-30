export interface WebAppConfig {
  id: string;
  name: string;
  url: string;
  iconPath: string;
  userAgent?: string | null;
  injectCss?: string | null;
  injectJs?: string | null;
  createdAt: number;
  updatedAt: number;
}

export interface WebAppInput {
  id?: string;
  name: string;
  url: string;
  iconPath?: string;
  iconSourceUrl?: string;
  userAgent?: string;
  injectCss?: string;
  injectJs?: string;
}

export interface SiteMetadata {
  title?: string | null;
  iconUrl: string;
  siteUrl: string;
  warning?: string | null;
}

export type AppView = 'grid' | 'list';

export interface UpdateStatus {
  current: string;
  enabled: boolean;
  available: string | null;
}
