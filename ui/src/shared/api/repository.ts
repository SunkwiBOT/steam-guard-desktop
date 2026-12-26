import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';

import { UrlDestination } from '$bindings/UrlDestination';

import { invoke } from './transport';

export const openRepository = async (): Promise<void> => {
  try {
    await invoke('open_url', {
      destination: UrlDestination.PROJECT_PAGE,
    });
  } catch (e: unknown) {
    sayError(e);
  }
};
