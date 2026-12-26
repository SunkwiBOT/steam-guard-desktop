import AppDialog from '@sunkwi/steam-kit/components/AppDialog';
import MessageText from '@sunkwi/steam-kit/components/MessageText';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import {
  DialogFooter,
  DialogHeader,
  DialogSize,
  DialogText,
} from '@sunkwi/steam-kit/primitives/dialog';
import Input from '@sunkwi/steam-kit/primitives/input';
import { Copy, X } from 'lucide-react';

import { t } from '$i18n/i18n';

import {
  closeManualCopy,
  MANUAL_COPY_DIALOG,
  useManualCopyStore,
} from '../manual-copy.store';

const ManualCopyDialog = () => {
  const copy = useManualCopyStore((store) => store.copy);

  if (!copy) {
    return null;
  }

  const {
    account,
    label,
    value,
  } = copy;

  return (
    <AppDialog id={MANUAL_COPY_DIALOG} onClose={closeManualCopy} size={DialogSize.SMALL}>
      <DialogHeader
        icon={Copy}
        title={t.clipboard_copy_label({
          value: label,
        })}
      />
      <DialogText><MessageText account={account} content={t.server_copy_by_hand()} /></DialogText>
      <Input
        aria-label={label}
        data-autofocus={true}
        // ! `select` alone selects nothing on an iPhone.
        onFocus={({
          currentTarget,
        }) => currentTarget.setSelectionRange(0, value.length)}
        readOnly={true}
        value={value}
      />
      <DialogFooter>
        <Button icon={X} onClick={closeManualCopy} size={ButtonSize.DEFAULT} variant={ButtonVariant.DEFAULT}>
          {t.common_close()}
        </Button>
      </DialogFooter>
    </AppDialog>
  );
};

export default ManualCopyDialog;
