import { post, send } from '@sunkwi/steam-kit/api/http.utils';

import { ServerErrorCode } from '$bindings/ServerErrorCode';
import type { SessionResponse } from '$bindings/SessionResponse';
import type { SessionState } from '$bindings/SessionState';
import { resolveErrorCode } from '$utils/errors.utils';

let current: SessionState | null = null;

export const canSignOut = (): boolean => current?.can_sign_out ?? false;

const fetchSession = async (): Promise<SessionState> => {
  const response = await send('api/session');
  const {
    session,
  }: SessionResponse = await response.json();

  return session;
};

export const openSession = async (): Promise<boolean> => {
  current = await fetchSession();

  return current.signed_in;
};

// ! Not the same one once the server has restarted, even for a visitor Home Assistant signs in.
export const sameSession = async (): Promise<boolean> => {
  const session = await fetchSession();

  return session.signed_in && session.server_run === current?.server_run;
};

// ! A new page starts from nothing: no name, code or half-typed password outlives a session.
export const restart = (): void => location.reload();

export const signIn = async (password: string): Promise<void> => {
  await post('api/login', {
    password,
  });
  restart();
};

export const signOut = async (): Promise<void> => {
  await post('api/logout');
  restart();
};

// ! Never settles once the session has ended: the page is on its way out.
export const whileSignedIn = async <Result>(request: Promise<Result>): Promise<Result> => {
  try {
    return await request;
  } catch (e: unknown) {
    if (resolveErrorCode(e) !== ServerErrorCode.UNAUTHORIZED) {
      throw e;
    }

    restart();

    return new Promise<never>(() => undefined);
  }
};
