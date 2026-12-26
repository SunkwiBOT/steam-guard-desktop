import Dialogs from '@sunkwi/steam-kit/components/Dialogs';
import { BACKUP_DIALOG } from '@sunkwi/steam-kit/features/backup/backup.store';
import BackupDialog from '@sunkwi/steam-kit/features/backup/components/BackupDialog';
import Breadcrumb from '@sunkwi/steam-kit/features/folders/components/Breadcrumb';
import FolderEditorDialog from '@sunkwi/steam-kit/features/folders/components/FolderEditorDialog';
import FolderNameDialog from '@sunkwi/steam-kit/features/folders/components/FolderNameDialog';
import { FOLDER_EDITOR_DIALOG, FOLDER_NAME_DIALOG } from '@sunkwi/steam-kit/features/folders/folders.store';
import { SETTINGS_DIALOG } from '@sunkwi/steam-kit/features/settings/settings.store';
import { GUARD_DIALOG } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import UpdateDialog from '@sunkwi/steam-kit/features/updates/components/UpdateDialog';
import { UPDATE_DIALOG } from '@sunkwi/steam-kit/features/updates/updates.store';
import VaultOfferDialog from '@sunkwi/steam-kit/features/vault/components/VaultOfferDialog';
import VaultPasswordDialog from '@sunkwi/steam-kit/features/vault/components/VaultPasswordDialog';
import { useVaultPasswordMissing } from '@sunkwi/steam-kit/features/vault/vault.queries';
import {
  VAULT_DIALOG,
  VAULT_OFFER_DIALOG,
  VAULT_PASSWORD_DIALOG,
} from '@sunkwi/steam-kit/features/vault/vault.store';

import AccountGrid from '$features/accounts/components/AccountGrid';
import { ADD_ACCOUNT_DIALOG } from '$features/add-account/add-account.store';
import AddAccountDialog from '$features/add-account/components/AddAccountDialog';
import ManualCopyDialog from '$features/server/components/ManualCopyDialog';
import VaultSetupPage from '$features/server/components/VaultSetupPage';
import { MANUAL_COPY_DIALOG } from '$features/server/manual-copy.store';
import SettingsDialog from '$features/settings/components/SettingsDialog';
import SteamGuardDialog from '$features/steam-guard/components/SteamGuardDialog';
import VaultSettingsDialog from '$features/vault/components/VaultSettingsDialog';

import Footer from './Footer';
import Header from './Header';

const SETUP_DIALOGS = {
  [VAULT_PASSWORD_DIALOG]: VaultPasswordDialog,
};

const DIALOGS = {
  ...SETUP_DIALOGS,
  [BACKUP_DIALOG]: BackupDialog,
  [FOLDER_EDITOR_DIALOG]: FolderEditorDialog,
  [FOLDER_NAME_DIALOG]: FolderNameDialog,
  [GUARD_DIALOG]: SteamGuardDialog,
  [MANUAL_COPY_DIALOG]: ManualCopyDialog,
  [ADD_ACCOUNT_DIALOG]: AddAccountDialog,
  [SETTINGS_DIALOG]: SettingsDialog,
  [UPDATE_DIALOG]: UpdateDialog,
  [VAULT_DIALOG]: VaultSettingsDialog,
  [VAULT_OFFER_DIALOG]: VaultOfferDialog,
};

const Interface = () => {
  if (useVaultPasswordMissing()) {
    return (
      <>
        <VaultSetupPage />
        <Dialogs dialogs={SETUP_DIALOGS} />
      </>
    );
  }

  return (
    <>
      <Header />
      <Breadcrumb className="min-h-8.5 pt-2" decorated={true} />
      <main className="flex min-h-0 flex-auto flex-col gap-2.5 overflow-x-hidden overflow-y-auto px-3.5 pt-3 pb-2.5">
        <AccountGrid />
      </main>
      <Footer />
      <Dialogs dialogs={DIALOGS} />
    </>
  );
};

export default Interface;
