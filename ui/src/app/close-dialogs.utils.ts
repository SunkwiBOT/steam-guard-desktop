import { BACKUP_DIALOG, closeBackup } from '@sunkwi/steam-kit/features/backup/backup.store';
import {
  answerFolderName,
  closeFolderEditor,
  FOLDER_EDITOR_DIALOG,
  FOLDER_NAME_DIALOG,
  useFoldersStore,
} from '@sunkwi/steam-kit/features/folders/folders.store';
import { closeSettings, SETTINGS_DIALOG } from '@sunkwi/steam-kit/features/settings/settings.store';
import { closeGuardDialog, GUARD_DIALOG } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import { closeVaultDialog, VAULT_DIALOG } from '@sunkwi/steam-kit/features/vault/vault.store';
import { cancelConfirm, CONFIRM_DIALOG } from '@sunkwi/steam-kit/stores/confirm.store';
import { closeDialog, useDialogsStore } from '@sunkwi/steam-kit/stores/dialogs.store';

import { ADD_ACCOUNT_DIALOG, closeAddAccount } from '$features/add-account/add-account.store';
import { closeManualCopy, MANUAL_COPY_DIALOG } from '$features/server/manual-copy.store';
import { cancelSettings } from '$features/settings/settings-draft.store';

const CLOSERS: Readonly<Record<string, () => void>> = {
  [ADD_ACCOUNT_DIALOG]: closeAddAccount,
  [BACKUP_DIALOG]: closeBackup,
  [CONFIRM_DIALOG]: cancelConfirm,
  [FOLDER_EDITOR_DIALOG]: () => closeFolderEditor(useFoldersStore.getState().editor?.folderId ?? ''),
  [FOLDER_NAME_DIALOG]: () => answerFolderName(null),
  [GUARD_DIALOG]: closeGuardDialog,
  [MANUAL_COPY_DIALOG]: closeManualCopy,
  [SETTINGS_DIALOG]: () => {
    cancelSettings();
    closeSettings();
  },
  [VAULT_DIALOG]: () => {
    cancelSettings();
    closeVaultDialog();
  },
};

export const closeEveryDialog = (): void => {
  for (const {
    id,
  } of useDialogsStore.getState().dialogs.toReversed()) {
    const close = CLOSERS[id];

    if (close) {
      close();
    } else {
      closeDialog(id);
    }
  }
};
