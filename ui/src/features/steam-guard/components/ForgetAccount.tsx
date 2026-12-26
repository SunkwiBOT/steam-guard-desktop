import MessageText from '@sunkwi/steam-kit/components/MessageText';
import ActionRow from '@sunkwi/steam-kit/features/steam-guard/components/ActionRow';
import { closeGuardDialog } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import { useGuardFlow } from '@sunkwi/steam-kit/features/steam-guard/guard-flow.store';
import type { GuardSlotPropsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import Note from '@sunkwi/steam-kit/primitives/note';
import { Trash2, X } from 'lucide-react';

import { forgetAccount } from '$features/accounts/accounts.actions';
import { t } from '$i18n/i18n';

type ForgetAccountPropsType = GuardSlotPropsType;

const ForgetAccount = ({
  account,
  flow,
}: ForgetAccountPropsType) => {
  const disabled = useGuardFlow(flow, ({
    busy,
  }) => busy !== null);

  return (
    <>
      <Note><MessageText content={t.guard_forget_description()} /></Note>
      <ActionRow>
        <Button
          disabled={disabled}
          icon={account.pending ? X : Trash2}
          onClick={() => forgetAccount(account.steam_id, closeGuardDialog)}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.DESTRUCTIVE}
        >
          {t.guard_forget_action()}
        </Button>
      </ActionRow>
    </>
  );
};

export default ForgetAccount;
