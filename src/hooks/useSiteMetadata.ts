import { useCallback, useState } from 'react';
import { fetchSiteMetadata } from '@/api';
import type { SiteMetadata } from '@/types';
import { errorMessage, isValidWebUrl, normalizeUrl } from '@/utils';

export function useSiteMetadata() {
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const detect = useCallback(async (rawUrl: string): Promise<SiteMetadata | null> => {
    const normalized = normalizeUrl(rawUrl);
    if (!isValidWebUrl(normalized)) {
      setLoading(false);
      setError('Introduce una URL http o https válida.');
      return null;
    }

    setLoading(true);
    setError(null);
    try {
      return await fetchSiteMetadata(normalized);
    } catch (cause) {
      setError(errorMessage(cause, 'No se pudo leer el sitio. Puedes rellenar los datos a mano.'));
      return null;
    } finally {
      setLoading(false);
    }
  }, []);

  return { loading, error, detect };
}
