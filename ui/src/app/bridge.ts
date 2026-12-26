import { listenToKitEvents } from '@sunkwi/steam-kit/api/kit-events.utils';
import { loadAutostart } from '@sunkwi/steam-kit/features/settings/startup.store';
import { currentVault } from '@sunkwi/steam-kit/features/vault/vault.queries';
import { offerVaultPassword } from '@sunkwi/steam-kit/features/vault/vault.store';
import { isVaultPasswordMissing } from '@sunkwi/steam-kit/features/vault/vault.utils';
import { followWindow } from '@sunkwi/steam-kit/stores/window.store';
import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';

import { loadAppInfo } from '$api/app-info.store';
import { host } from '$api/host';
import {
  currentSnapshot,
  refetchSnapshot,
  subscribeToSnapshot,
} from '$api/snapshot.queries';
import { invoke, listen } from '$api/transport';
import { loadDefaultSettings } from '$features/settings/settings.store';
import { checkForUpdateOnSchedule } from '$features/updates/update-schedule.utils';
import { applyLanguage } from '$i18n/locale.store';
import { logError } from '$utils/log.utils';

import { closeEveryDialog } from './close-dialogs.utils';

const CHECK_INTERVAL_MS = 60 * 1000;

const followLanguage = (): void => {
  const settings = currentSnapshot()?.settings;

  if (settings) {
    // ! A server's own language says nothing of the person at the browser.
    applyLanguage(settings.language, host.server ? undefined : settings.resolved_language);
  }
};

// ! A dialog left open under the page that asks for a vault
// password would come back later, with what was typed in it.
const followSetup = (): (() => void) => {
  let isMissing = isVaultPasswordMissing(currentVault());

  return subscribeToSnapshot(() => {
    const wasMissing = isMissing;

    isMissing = isVaultPasswordMissing(currentVault());

    if (isMissing && !wasMissing) {
      closeEveryDialog();
    }
  });
};

const attempt = async (context: string, load: () => Promise<void>): Promise<void> => {
  try {
    await load();
  } catch (e: unknown) {
    logError(context, e);
  }
};

const syncSnapshot = (): Promise<void> => attempt('snapshot', refetchSnapshot);

const offerPassword = (): void => {
  const settings = currentSnapshot()?.settings;

  if (settings) {
    offerVaultPassword(settings.vault_offer_dismissed);
  }
};

const comeBack = async (): Promise<void> => {
  await syncSnapshot();
  await checkForUpdateOnSchedule(false);
};

const listenToBackend = (): Promise<(() => void)[]> => Promise.all([
  listenToKitEvents({
    listen,
  }, () => void syncSnapshot()),
  listen('state-changed', () => void syncSnapshot()),
  listen('tray-copy-failed', ({
    payload,
  }) => sayError(payload)),
]);

// ! Outside React: the backend is listened to once, whatever is on screen.
export const startBridge = async (): Promise<() => void> => {
  // ! Runs before what shows the snapshot renders again, so no text is drawn in the old language.
  const stopFollowing = subscribeToSnapshot(followLanguage);
  const stopFollowingSetup = followSetup();

  void loadAutostart();
  void attempt('default_settings', loadDefaultSettings);
  await Promise.all([
    attempt('app_info', loadAppInfo),
    refetchSnapshot().catch(sayError),
  ]);

  offerPassword();

  const unlisten = await listenToBackend();

  // ! What changed since the first snapshot was sent to nobody.
  void syncSnapshot();

  await invoke('frontend_ready');

  const leaveWindow = followWindow((active) => {
    if (active) {
      void comeBack();
    }
  });

  void checkForUpdateOnSchedule(true);

  const timer = setInterval(() => void checkForUpdateOnSchedule(false), CHECK_INTERVAL_MS);

  return () => {
    leaveWindow();
    clearInterval(timer);
    stopFollowing();
    stopFollowingSetup();
    unlisten.forEach((stop) => stop());
  };
};
