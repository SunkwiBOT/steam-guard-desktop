import { followVaultLock } from '@sunkwi/steam-kit/features/vault/vault.queries';
import type { RefusedCopyType } from '@sunkwi/steam-kit/host/host';
import { closeDialog, openDialog } from '@sunkwi/steam-kit/stores/dialogs.store';
import { create } from 'zustand';

export const MANUAL_COPY_DIALOG = 'MANUAL_COPY';

type ManualCopyStoreType = {
  copy: RefusedCopyType | null;
};

export const useManualCopyStore = create<ManualCopyStoreType>(() => ({
  copy: null,
}));

let stopFollowing: (() => void) | undefined;

export const closeManualCopy = (): void => {
  stopFollowing?.();
  stopFollowing = undefined;
  closeDialog(MANUAL_COPY_DIALOG);
  useManualCopyStore.setState({
    copy: null,
  });
};

export const openManualCopy = (copy: RefusedCopyType): void => {
  stopFollowing?.();
  // ! What it shows may come from the vault.
  stopFollowing = followVaultLock(closeManualCopy);
  useManualCopyStore.setState({
    copy,
  });
  openDialog(MANUAL_COPY_DIALOG);
};
