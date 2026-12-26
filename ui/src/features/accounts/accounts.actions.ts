import { forgetUnlessAccepted } from '@sunkwi/steam-kit/features/steam-guard/guard-account.actions';
import { askConfirm, CONFIRM_DIALOG } from '@sunkwi/steam-kit/stores/confirm.store';
import { isDialogOpen } from '@sunkwi/steam-kit/stores/dialogs.store';
import type { KitAccountType } from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { accountById } from '@sunkwi/steam-kit/utils/kit-snapshot.utils';
import { aboutAccount, rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { Trash2 } from 'lucide-react';

import { request, run } from '$api/commands';
import { t } from '$i18n/i18n';

export const refreshProfile = async (steamId: string): Promise<boolean> => {
  const account = accountById(steamId);

  if (!account) {
    return false;
  }

  const snapshot = await run('profile_refresh', {
    steamId,
  }, {
    account,
    success: {
      description: aboutAccount(t.profile_refresh_success_description, account),
      title: t.profile_refresh_success(),
    },
  });

  return snapshot !== null;
};

const forget = (account: KitAccountType): Promise<unknown> => request('steam_guard_forget', {
  steamId: account.steam_id,
}, {
  account,
  success: {
    description: rich(t.guard_forget_success, {
      account: account.display_name,
    }),
    title: t.account_forgotten_title(),
  },
});

export const forgetAccount = (steamId: string, onForgotten?: () => void): void => {
  const account = accountById(steamId);

  if (!account || isDialogOpen(CONFIRM_DIALOG)) {
    return;
  }

  askConfirm({
    account,
    action: async ({
      checked,
    }) => {
      if (!checked) {
        return false;
      }

      if (await forgetUnlessAccepted(account, () => forget(account))) {
        onForgotten?.();
      }

      return true;
    },
    busyLabel: t.guard_forget_pending,
    checkbox: {
      label: t.guard_forget_acknowledgement,
      required: true,
    },
    confirmLabel: t.guard_forget_action,
    danger: true,
    icon: Trash2,
    text: () => rich(t.guard_forget_warning, {
      account: account.display_name,
    }),
    title: t.guard_forget_title,
  });
};
