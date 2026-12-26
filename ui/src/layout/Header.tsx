import { SETTINGS_DIALOG } from '@sunkwi/steam-kit/features/settings/settings.store';
import UpdateButton from '@sunkwi/steam-kit/features/updates/components/UpdateButton';
import { ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import IconButton from '@sunkwi/steam-kit/primitives/icon-button';
import { openDialog } from '@sunkwi/steam-kit/stores/dialogs.store';
import { sayError } from '@sunkwi/steam-kit/utils/toasts.utils';
import {
  LogOut,
  Plus,
  RefreshCw,
  Settings,
} from 'lucide-react';

import { useCommand } from '$api/commands';
import { openRepository } from '$api/repository';
import { canSignOut, signOut } from '$api/session';
import { APP_ICON } from '$constants/app.constants';
import AccountSearch from '$features/accounts/components/AccountSearch';
import { openAddAccount } from '$features/add-account/add-account.store';
import { t } from '$i18n/i18n';

const leave = async (): Promise<void> => {
  try {
    await signOut();
  } catch (e: unknown) {
    sayError(e);
  }
};

const Header = () => {
  const {
    isPending: refreshing,
    mutate: refresh,
  } = useCommand('refresh');

  return (
    <header className="flex items-center gap-3.5 border-b bg-panel px-3.5 pt-3 pb-2.5 max-sm:flex-wrap max-sm:gap-2.5">
      <button
        aria-label={t.project_open_tooltip()}
        className="flex items-center rounded-xl border border-transparent hover:border-border-strong"
        data-tooltip={t.project_open_tooltip()}
        onClick={() => void openRepository()}
        type="button"
      >
        <img alt="" className="size-8.5" draggable={false} src={APP_ICON} />
      </button>
      <div className="flex items-center gap-1.5">
        <IconButton
          busy={refreshing}
          icon={RefreshCw}
          label={refreshing ? t.accounts_refresh_pending() : t.accounts_refresh()}
          onClick={() => refresh({})}
          variant={ButtonVariant.TOOLBAR}
        />
        <IconButton
          icon={Plus}
          iconSize={18}
          label={t.account_add_title()}
          onClick={openAddAccount}
          variant={ButtonVariant.TOOLBAR}
        />
        <IconButton
          icon={Settings}
          label={t.settings_title()}
          onClick={() => openDialog(SETTINGS_DIALOG)}
          variant={ButtonVariant.TOOLBAR}
        />
        {canSignOut() && (
          <IconButton
            icon={LogOut}
            label={t.server_logout_action()}
            onClick={() => void leave()}
            variant={ButtonVariant.TOOLBAR}
          />
        )}
        <UpdateButton />
      </div>
      <div className="ml-auto flex items-center gap-2 max-sm:flex-[1_1_100%]">
        <AccountSearch />
      </div>
    </header>
  );
};

export default Header;
