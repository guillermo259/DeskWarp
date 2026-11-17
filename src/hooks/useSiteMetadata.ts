import { useCallback, useState } from 'react';
import { fetchSiteMetadata } from '@/api';
import type { SiteMetadata } from '@/types';
import { errorMessage, isValidWebUrl, normalizeUrl } from '@/utils';

interface MetadataState {
  loading: boolean;
  data: SiteMetadata | null;
  error: string | null;
}

export function useSiteMetadata() {
  const [state, setState] = useState<MetadataState>({ loading: false, data: null, error: null });

  const detect = useCallback(async (rawUrl: string): Promise<SiteMetadata | null> => {
    const normalized = normalizeUrl(rawUrl);
    if (!isValidWebUrl(normalized)) {
      setState({
        loading: false,
        data: null,
        error: 'Introduce una URL http o https válida.',
      });
      return null;
    }

    setState({ loading: true, data: null, error: null });
    try {
      const data = await fetchSiteMetadata(normalized);
      setState({ loading: false, data, error: null });
      return data;
    } catch (cause) {
      setState({
        loading: false,
        data: null,
        error: errorMessage(
          cause,
          'No se pudo leer el sitio. Puedes rellenar los datos a mano.',
        ),
      });
      return null;
    }
  }, []);

  const reset = useCallback(() => {
    setState({ loading: false, data: null, error: null });
  }, []);

  return { ...state, detect, reset };
}
