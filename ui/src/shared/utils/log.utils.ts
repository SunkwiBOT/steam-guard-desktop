import { invoke } from '$api/transport';

// ! When even that fails, there is nowhere left to say it.
export const logError = (context: string, error: unknown): void => {
  invoke('log_frontend_error', {
    context,
    message: String(error),
  }).catch(() => undefined);
};
