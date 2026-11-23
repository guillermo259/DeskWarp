export function errorMessage(error: unknown, fallback = 'Ha ocurrido un error inesperado.'): string {
  if (typeof error === 'string' && error.trim()) {
    return error;
  }
  if (error instanceof Error && error.message.trim()) {
    return error.message;
  }
  return fallback;
}

export function pluralize(count: number, singular: string, plural: string): string {
  return `${count} ${count === 1 ? singular : plural}`;
}

export function normalizeText(value: string): string {
  return value
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase();
}

const isApplePlatform =
  typeof navigator !== 'undefined' && /Mac|iPhone|iPad|iPod/.test(navigator.platform);

/** Etiqueta de un atajo con el modificador de la plataforma: «⌘K» o «Ctrl K». */
export function shortcutLabel(key: string): string {
  return isApplePlatform ? `⌘${key}` : `Ctrl ${key}`;
}
