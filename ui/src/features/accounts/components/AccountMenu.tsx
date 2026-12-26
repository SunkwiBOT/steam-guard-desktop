import { BackupMode } from '@sunkwi/steam-kit/features/backup/backup.constants';
import { openBackup } from '@sunkwi/steam-kit/features/backup/backup.store';
import AccountColourItems from '@sunkwi/steam-kit/features/folders/components/AccountColourItems';
import AccountFolderItems from '@sunkwi/steam-kit/features/folders/components/AccountFolderItems';
import { copyGuardCode } from '@sunkwi/steam-kit/features/steam-guard/copy-code.utils';
import { openGuardDialog } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import { ContextMenuItem, ContextMenuSeparator } from '@sunkwi/steam-kit/primitives/context-menu';
import { MenuItemVariant } from '@sunkwi/steam-kit/utils/menu.styles';
import {
  Copy,
  Download,
  LogIn,
  RefreshCw,
  ShieldCheck,
  Trash2,
} from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import { t } from '$i18n/i18n';

import { forgetAccount, refreshProfile } from '../accounts.actions';

type AccountMenuPropsType = {
  locked: boolean;
  steamId: string;
};

// ! Reads its account itself: a card whose name changes does not draw a closed menu again.
const AccountMenu = ({
  locked,
  steamId,
}: AccountMenuPropsType) => {
  const account = useSnapshot(({
    accounts,
  }) => accounts.find((entry) => entry.steam_id === steamId));

  if (!account) {
    return null;
  }

  const {
    has_tokens: signedIn,
    pending,
  } = account;

  const open = (signIn: boolean): void => openGuardDialog(steamId, {
    signIn,
  });

  return (
    <>
      <ContextMenuItem onSelect={() => open(false)} variant={MenuItemVariant.DEFAULT}>
        <ShieldCheck />
        {pending ? t.guard_pending_resume_action() : t.guard_open_action()}
      </ContextMenuItem>
      {!pending && (
        <ContextMenuItem onSelect={() => void copyGuardCode(steamId)} variant={MenuItemVariant.ACCENT}>
          <Copy />
          {t.guard_code_copy()}
        </ContextMenuItem>
      )}
      {!locked && !signedIn && !pending && (
        <ContextMenuItem onSelect={() => open(true)} variant={MenuItemVariant.DEFAULT}>
          <LogIn />
          {t.guard_sign_in_again()}
        </ContextMenuItem>
      )}
      <ContextMenuSeparator />
      <AccountFolderItems account={account} announced={true} />
      <ContextMenuSeparator />
      <AccountColourItems account={account} />
      <ContextMenuSeparator />
      <ContextMenuItem onSelect={() => void refreshProfile(steamId)} variant={MenuItemVariant.DEFAULT}>
        <RefreshCw />
        {t.profile_refresh_action()}
      </ContextMenuItem>
      {!pending && (
        <ContextMenuItem
          onSelect={() => openBackup({
            mode: BackupMode.EXPORT,
            steamId,
          })}
          variant={MenuItemVariant.DEFAULT}
        >
          <Download />
          {t.backup_export_account_action()}
        </ContextMenuItem>
      )}
      <ContextMenuItem onSelect={() => forgetAccount(steamId)} variant={MenuItemVariant.DESTRUCTIVE}>
        <Trash2 />
        {t.guard_forget_action()}
      </ContextMenuItem>
    </>
  );
};

export default AccountMenu;
