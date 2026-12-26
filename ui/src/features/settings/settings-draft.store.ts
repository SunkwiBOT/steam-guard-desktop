import type { Language } from '@sunkwi/steam-kit/constants/language.constants';
import { createSettingsDraft } from '@sunkwi/steam-kit/features/settings/settings-draft.utils';
import { saveAutostart, useStartupStore } from '@sunkwi/steam-kit/features/settings/startup.store';
import type { VaultLockSettingType } from '@sunkwi/steam-kit/features/vault/vault.types';

import { run } from '$api/commands';
import { currentSnapshot, useSnapshot } from '$api/snapshot.queries';
import type { SettingsDto } from '$bindings/SettingsDto';
import { checkForUpdateOnSchedule } from '$features/updates/update-schedule.utils';
import { currentPreference, useLanguagePreference } from '$i18n/locale.store';

import { useSettingsStore } from './settings.store';
import type { AppSettingsType } from './settings.types';

type SavedSourceType = {
  autostart: boolean | undefined;
  language: Language;
  settings: SettingsDto | null;
};

const savedSettings = ({
  autostart,
  language,
  settings,
}: SavedSourceType): Partial<AppSettingsType> => ({
  autostart,
  ...settings && {
    blurCodes: settings.blur_codes,
    closeToTray: settings.close_to_tray,
    language,
    searchScope: settings.search_scope,
    showAccountNames: settings.show_account_names,
    showSteamIds: settings.show_steam_ids,
    updateInterval: settings.update_interval,
    vaultLockInterval: settings.vault_lock_interval,
  },
});

const readSaved = (): Partial<AppSettingsType> => savedSettings({
  autostart: useStartupStore.getState().autostart?.enabled,
  language: currentPreference(),
  settings: currentSnapshot()?.settings ?? useSettingsStore.getState().defaults,
});

const useSaved = (): Partial<AppSettingsType> => {
  const autostart = useStartupStore((store) => store.autostart?.enabled);
  const defaults = useSettingsStore((store) => store.defaults);
  const language = useLanguagePreference();
  const settings = useSnapshot((snapshot) => snapshot.settings);

  return savedSettings({
    autostart,
    language,
    settings: settings ?? defaults,
  });
};

const saveUpdateInterval = async (interval: AppSettingsType['updateInterval']): Promise<boolean> => {
  const snapshot = await run('set_update_interval', {
    interval,
  });

  if (snapshot) {
    void checkForUpdateOnSchedule(false);
  }

  return snapshot !== null;
};

export const {
  cancelSettings,
  editSetting,
  saveSettings,
  useSetting,
  useSettingsState,
} = createSettingsDraft<AppSettingsType>({
  readSaved,
  savers: {
    autostart: saveAutostart,
    blurCodes: async (enabled) => await run('set_blur_codes', {
      enabled,
    }) !== null,
    closeToTray: async (closeToTray) => await run('set_close_to_tray', {
      closeToTray,
    }) !== null,
    language: async (language) => await run('set_language', {
      language,
    }) !== null,
    searchScope: async (scope) => await run('set_search_scope', {
      scope,
    }) !== null,
    showAccountNames: async (visible) => await run('set_show_account_names', {
      visible,
    }) !== null,
    showSteamIds: async (visible) => await run('set_steam_ids_visible', {
      visible,
    }) !== null,
    updateInterval: saveUpdateInterval,
    vaultLockInterval: async (interval) => await run('set_vault_lock_interval', {
      interval,
    }) !== null,
  },
  useSaved,
});

export const useVaultLockSetting = (): VaultLockSettingType | undefined => {
  const {
    saving,
  } = useSettingsState();
  const value = useSetting('vaultLockInterval');

  return value && {
    onChange: (interval) => editSetting('vaultLockInterval', interval),
    saving,
    value,
  };
};
