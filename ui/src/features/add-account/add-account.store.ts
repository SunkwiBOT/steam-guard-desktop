import { ToastKind } from '@sunkwi/steam-kit/constants/toasts.constants';
import { openGuardDialog } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import { createGuardFlow, type GuardFlowType } from '@sunkwi/steam-kit/features/steam-guard/guard-flow.store';
import { GuardAction } from '@sunkwi/steam-kit/features/steam-guard/steam-guard.constants';
import { closeDialog, openDialog } from '@sunkwi/steam-kit/stores/dialogs.store';
import { accountById } from '@sunkwi/steam-kit/utils/kit-snapshot.utils';
import { aboutAccount } from '@sunkwi/steam-kit/utils/messages.utils';
import { toast } from '@sunkwi/steam-kit/utils/toasts.utils';
import { create } from 'zustand';

import { request } from '$api/commands';
import type { LoginResult } from '$bindings/LoginResult';
import { t } from '$i18n/i18n';

export const ADD_ACCOUNT_DIALOG = 'ACCOUNT_ADD';

type AddAccountStoreType = {
  flow: GuardFlowType | null;
};

export const useAddAccountStore = create<AddAccountStoreType>(() => ({
  flow: null,
}));

const {
  getState,
  setState,
} = useAddAccountStore;

const stopFlow = (): void => {
  const {
    flow,
  } = getState();

  setState({
    flow: null,
  });
  flow?.close();
};

export const closeAddAccount = (): void => {
  closeDialog(ADD_ACCOUNT_DIALOG);
  stopFlow();
};

const finish = (steamId: string | undefined): void => {
  closeAddAccount();

  if (steamId !== undefined) {
    openGuardDialog(steamId, {
      signIn: false,
    });
  }
};

// ! Linking an account already in the vault would offer to remove its working authenticator.
const continueSignedIn = async ({
  steam_id: steamId,
  stored,
}: LoginResult, flow: GuardFlowType): Promise<void> => {
  if (stored) {
    const outcome = await flow.session.run(GuardAction.LOGIN, () => request('snapshot'));

    if (!outcome.done) {
      return;
    }

    const account = accountById(steamId);

    if (account && !account.pending) {
      toast(ToastKind.SUCCESS, t.guard_sign_in_success(), {
        account,
        description: aboutAccount(t.guard_sign_in_success_description, account),
      });
      finish(steamId);

      return;
    }
  }

  await flow.link.start(steamId);
};

export const openAddAccount = (): void => {
  stopFlow();
  setState({
    flow: createGuardFlow({
      onImported: (addedIds) => finish(addedIds.length === 1 ? addedIds[0] : undefined),
      onLinked: finish,
      onSignedIn: (result, _purpose, flow) => continueSignedIn(result, flow),
      steamId: null,
    }),
  });
  openDialog(ADD_ACCOUNT_DIALOG);
};
