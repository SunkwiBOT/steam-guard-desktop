import type { KitEventsType } from '@sunkwi/steam-kit/api/kit-events.utils';
import type { Language } from '@sunkwi/steam-kit/constants/language.constants';

import type { AppInfoDto } from '$bindings/AppInfoDto';
import type { BackupImportDto } from '$bindings/BackupImportDto';
import type { CodeInfo } from '$bindings/CodeInfo';
import type { ConfirmationItem } from '$bindings/ConfirmationItem';
import type { CreatedFolderDto } from '$bindings/CreatedFolderDto';
import type { GuardKind } from '$bindings/GuardKind';
import type { LinkStart } from '$bindings/LinkStart';
import type { LoginBegin } from '$bindings/LoginBegin';
import type { LoginResult } from '$bindings/LoginResult';
import type { LogSnapshot } from '$bindings/LogSnapshot';
import type { PickKind } from '$bindings/PickKind';
import type { SearchScope } from '$bindings/SearchScope';
import type { SettingsDto } from '$bindings/SettingsDto';
import type { SnapshotDto } from '$bindings/SnapshotDto';
import type { UpdateInfoDto } from '$bindings/UpdateInfoDto';
import type { UpdateInterval } from '$bindings/UpdateInterval';
import type { UrlDestination } from '$bindings/UrlDestination';
import type { VaultLockInterval } from '$bindings/VaultLockInterval';

export type AppCommandsType = {
  account_login_name: {
    args: {
      steamId: string;
    };
    result: string;
  };
  app_info: {
    args: undefined;
    result: AppInfoDto;
  };
  apply_update: {
    args: {
      version: string;
    };
    result: null;
  };
  assign_folder: {
    args: {
      folderId: string | null;
      steamId: string;
    };
    result: SnapshotDto;
  };
  authenticator_lock: {
    args: undefined;
    result: SnapshotDto;
  };
  authenticator_set_passphrase: {
    args: {
      currentPassword?: string | null;
      passphrase: string | null;
    };
    result: SnapshotDto;
  };
  authenticator_start_over: {
    args: {
      passphrase: string;
    };
    result: SnapshotDto;
  };
  authenticator_unlock: {
    args: {
      passphrase: string;
    };
    result: SnapshotDto;
  };
  autostart_status: {
    args: undefined;
    result: boolean;
  };
  check_for_update: {
    args: undefined;
    result: UpdateInfoDto | null;
  };
  clipboard_write_text: {
    args: {
      text: string;
    };
    result: null;
  };
  create_folder: {
    args: {
      color?: string | null;
      icon?: string | null;
      name: string;
    };
    result: CreatedFolderDto;
  };
  default_settings: {
    args: undefined;
    result: SettingsDto;
  };
  delete_folder: {
    args: {
      id: string;
    };
    result: SnapshotDto;
  };
  download_update: {
    args: undefined;
    result: string;
  };
  frontend_ready: {
    args: undefined;
    result: null;
  };
  log_frontend_error: {
    args: {
      context: string;
      message: string;
    };
    result: null;
  };
  logs_open_directory: {
    args: undefined;
    result: null;
  };
  logs_snapshot: {
    args: {
      previous: boolean;
    };
    result: LogSnapshot;
  };
  open_release_link: {
    args: {
      url: string;
    };
    result: null;
  };
  open_url: {
    args: {
      destination: UrlDestination;
    };
    result: null;
  };
  profile_refresh: {
    args: {
      steamId: string;
    };
    result: SnapshotDto;
  };
  refresh: {
    args: undefined;
    result: SnapshotDto;
  };
  set_account_color: {
    args: {
      color: string | null;
      steamId: string;
    };
    result: SnapshotDto;
  };
  set_autostart: {
    args: {
      enabled: boolean;
    };
    result: boolean;
  };
  set_blur_codes: {
    args: {
      enabled: boolean;
    };
    result: SnapshotDto;
  };
  set_close_to_tray: {
    args: {
      closeToTray: boolean;
    };
    result: SnapshotDto;
  };
  set_folder_color: {
    args: {
      color: string | null;
      id: string;
    };
    result: SnapshotDto;
  };
  set_folder_icon: {
    args: {
      icon: string | null;
      id: string;
    };
    result: SnapshotDto;
  };
  set_language: {
    args: {
      language: Language;
    };
    result: SnapshotDto;
  };
  set_search_scope: {
    args: {
      scope: SearchScope;
    };
    result: SnapshotDto;
  };
  set_show_account_names: {
    args: {
      visible: boolean;
    };
    result: SnapshotDto;
  };
  set_steam_ids_visible: {
    args: {
      visible: boolean;
    };
    result: SnapshotDto;
  };
  set_update_interval: {
    args: {
      interval: UpdateInterval;
    };
    result: SnapshotDto;
  };
  set_vault_lock_interval: {
    args: {
      interval: VaultLockInterval;
    };
    result: SnapshotDto;
  };
  set_vault_offer_dismissed: {
    args: undefined;
    result: SnapshotDto;
  };
  snapshot: {
    args: undefined;
    result: SnapshotDto;
  };
  steam_guard_clear_picked_file: {
    args: {
      kind: PickKind;
    };
    result: null;
  };
  steam_guard_code: {
    args: {
      steamId: string;
    };
    result: CodeInfo;
  };
  steam_guard_confirmation_action: {
    args: {
      accept: boolean;
      id: string;
      nonce: string;
      steamId: string;
    };
    result: null;
  };
  steam_guard_confirmations: {
    args: {
      steamId: string;
    };
    result: ConfirmationItem[];
  };
  steam_guard_export_backup: {
    args: {
      password: string | null;
      steamId: string | null;
    };
    result: number | null;
  };
  steam_guard_forget: {
    args: {
      steamId: string;
    };
    result: SnapshotDto;
  };
  steam_guard_import: {
    args: {
      passkey?: string | null;
    };
    result: SnapshotDto;
  };
  steam_guard_import_backup: {
    args: {
      password: string | null;
    };
    result: BackupImportDto;
  };
  steam_guard_link_cancel: {
    args: {
      sessionId: string;
    };
    result: null;
  };
  steam_guard_link_finalize: {
    args: {
      confirmCode: string;
      sessionId: string;
    };
    result: SnapshotDto;
  };
  steam_guard_link_revoke: {
    args: {
      revocationCode: string;
      sessionId: string;
    };
    result: null;
  };
  steam_guard_link_start: {
    args: {
      steamId: string;
    };
    result: LinkStart;
  };
  steam_guard_link_transfer_finish: {
    args: {
      sessionId: string;
      smsCode: string;
    };
    result: SnapshotDto;
  };
  steam_guard_link_transfer_start: {
    args: {
      sessionId: string;
    };
    result: null;
  };
  steam_guard_login_cancel: {
    args: {
      sessionId: string;
    };
    result: null;
  };
  steam_guard_login_finish: {
    args: {
      code?: string | null;
      guardKind?: GuardKind | null;
      sessionId: string;
    };
    result: LoginResult;
  };
  steam_guard_login_password: {
    args: {
      password: string;
      steamId: string;
    } | {
      accountName: string;
      password: string;
    };
    result: LoginBegin;
  };
  // ! The picked path stays in Rust: only the name of the file reaches the page.
  steam_guard_pick_file: {
    args: {
      kind: PickKind;
    };
    result: string | null;
  };
  steam_guard_remove: {
    args: {
      revocationCode?: string | null;
      steamId: string;
    };
    result: SnapshotDto;
  };
  steam_guard_revocation_code: {
    args: {
      steamId: string;
    };
    result: string;
  };
  tray_shown: {
    args: undefined;
    result: boolean;
  };
  update_folder: {
    args: {
      color: string | null;
      icon: string | null;
      id: string;
      name: string;
    };
    result: SnapshotDto;
  };
};

export type AppEventsType = KitEventsType & {
  'state-changed': undefined;
  'tray-copy-failed': string;
};
