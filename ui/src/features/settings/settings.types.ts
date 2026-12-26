import type { Language } from '@sunkwi/steam-kit/constants/language.constants';

import type { SearchScope } from '$bindings/SearchScope';
import type { UpdateInterval } from '$bindings/UpdateInterval';
import type { VaultLockInterval } from '$bindings/VaultLockInterval';

export type AppSettingsType = {
  autostart: boolean;
  blurCodes: boolean;
  closeToTray: boolean;
  language: Language;
  searchScope: SearchScope;
  showAccountNames: boolean;
  showSteamIds: boolean;
  updateInterval: UpdateInterval;
  vaultLockInterval: VaultLockInterval;
};
