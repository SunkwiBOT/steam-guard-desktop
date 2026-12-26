import type { PickedFile } from '@sunkwi/steam-kit/constants/files.constants';
import { ToastLook } from '@sunkwi/steam-kit/constants/toasts.constants';
import { openSettings } from '@sunkwi/steam-kit/features/settings/settings.store';
import { provideKitHost } from '@sunkwi/steam-kit/host/host';
import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';

import { currentAppInfo } from '$api/app-info.store';
import { request, run } from '$api/commands';
import { host } from '$api/host';
import { copyOnServerPage } from '$api/server-clipboard';
import {
  applySnapshot,
  currentSnapshot,
  isSnapshot,
  subscribeToSnapshot,
} from '$api/snapshot.queries';
import { invoke } from '$api/transport';
import { PickKind } from '$bindings/PickKind';
import { SERVER_PASSWORD_MIN_CHARS } from '$bindings/ServerPassword';
import { UiErrorCode } from '$constants/errors.constants';
import { openManualCopy } from '$features/server/manual-copy.store';
import { SettingsSection } from '$features/settings/settings.constants';
import { t } from '$i18n/i18n';
import { currentLocale } from '$i18n/locale.store';
import { errorMessage, resolveErrorCode } from '$utils/errors.utils';

import { kitSnapshot } from './kit-snapshot.utils';

const ERROR_TOAST_MS = 8000;

const copyText = async (text: Promise<string>): Promise<void> => {
  if (!host.server) {
    await invoke('clipboard_write_text', {
      text: await text,
    });

    return;
  }

  if (!await copyOnServerPage(text)) {
    throw new Error(UiErrorCode.CLIPBOARD_UNAVAILABLE);
  }
};

const openLink = async (url: string): Promise<void> => {
  try {
    await invoke('open_release_link', {
      url,
    });
  } catch (e: unknown) {
    sayError(e);
  }
};

const askForFile = {
  clear: (kind: PickedFile) => invoke('steam_guard_clear_picked_file', {
    kind: PickKind[kind],
  }),
  pick: (kind: PickedFile) => invoke('steam_guard_pick_file', {
    kind: PickKind[kind],
  }),
  texts: {
    backup: t.backup_file_label,
    browse: t.common_browse,
    empty: t.common_file_empty,
    mafile: t.guard_import_file_label,
    opening: t.common_opening,
  },
};

export const connectKit = (): void => provideKitHost({
  backupExtension: () => currentAppInfo().backup_extension,
  commands: {
    request,
    run,
  },
  ...(host.server && {
    copyByHand: openManualCopy,
  }),
  copyText,
  errorMessage,
  filePicker: askForFile,
  guard: {
    newAccount: {
      finishText: t.guard_login_finish_new_description,
      introText: t.guard_login_add_description,
      namePlaceholder: t.guard_login_name_placeholder,
    },
    signInNamesAccount: false,
    startOver: null,
  },
  locale: currentLocale,
  openLink,
  openVaultSettings: () => openSettings(SettingsSection.VAULT),
  policy: {
    localFolders: host.localFolders,
    protectedBackupText: host.plainBackup ? null : t.server_backup_description,
    requiredPassword: host.plainVault
      ? null
      : {
          minChars: SERVER_PASSWORD_MIN_CHARS,
        },
  },
  resolveErrorCode,
  snapshot: {
    apply: (value) => {
      if (isSnapshot(value)) {
        applySnapshot(value);
      }
    },
    read: () => {
      const snapshot = currentSnapshot();

      return snapshot && kitSnapshot(snapshot);
    },
    subscribe: subscribeToSnapshot,
  },
  startup: host.startup
    ? {
        isTrayShown: () => invoke('tray_shown'),
        readAutostart: () => invoke('autostart_status'),
        setAutostart: (enabled) => invoke('set_autostart', {
          enabled,
        }),
      }
    : null,
  texts: {
    ...t,
    account_login_name_value: t.guard_login_name_label,
    clock_drift_notice: host.server ? t.server_clock_drift_notice : t.clock_drift_notice,
    guard_import_description: host.localFolders ? t.guard_import_description : t.server_import_description,
  },
  toasts: {
    errorDurationMs: ERROR_TOAST_MS,
    look: ToastLook.TINTED,
  },
  ...(host.companionApp && {
    unprovenExport: {
      text: t.server_export_unproven,
      title: t.server_export_unproven_title,
    },
  }),
});
