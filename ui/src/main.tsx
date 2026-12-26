import '@fontsource-variable/inter';
import './styles/globals.css';

import { Language } from '@sunkwi/steam-kit/constants/language.constants';
import { suppressNativeContextMenu } from '@sunkwi/steam-kit/utils/context-menu.utils';
import { type ReactNode, StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { host } from '$api/host';
import { openSession } from '$api/session';
import { startBridge } from '$app/bridge';
import { connectKit } from '$app/kit-host';
import ServerErrorPage from '$features/server/components/ServerErrorPage';
import SignInPage from '$features/server/components/SignInPage';
import { applyLanguage } from '$i18n/locale.store';
import App from '$layout/App';
import Interface from '$layout/Interface';
import { logError } from '$utils/log.utils';

// ! Not logged: the log is on the server, which only takes it from a visitor signed in.
const pageBeforeSignIn = async (): Promise<ReactNode> => {
  try {
    return await openSession() ? null : <SignInPage />;
  } catch (e: unknown) {
    return <ServerErrorPage error={e} />;
  }
};

const start = async (): Promise<void> => {
  const root = document.getElementById('app');

  if (!root) {
    throw new Error('Missing #app element');
  }

  connectKit();
  applyLanguage(Language.AUTO);
  suppressNativeContextMenu();

  const outside = host.server ? await pageBeforeSignIn() : null;

  createRoot(root).render(
    <StrictMode>
      <App>{outside ?? <Interface />}</App>
    </StrictMode>,
  );

  if (!outside) {
    await startBridge();
  }
};

start().catch((e: unknown) => logError('start', e));
