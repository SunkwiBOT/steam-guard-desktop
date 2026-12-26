import FlowDialog from '@sunkwi/steam-kit/features/steam-guard/components/FlowDialog';
import { UserPlus } from 'lucide-react';

import { t } from '$i18n/i18n';

import {
  ADD_ACCOUNT_DIALOG,
  closeAddAccount,
  useAddAccountStore,
} from '../add-account.store';
import AddAccountScreen from './AddAccountScreen';

const AddAccountDialog = () => {
  const flow = useAddAccountStore((store) => store.flow);

  return flow && (
    <FlowDialog
      flow={flow}
      icon={UserPlus}
      id={ADD_ACCOUNT_DIALOG}
      lockedText={t.account_add_vault_locked()}
      onClose={closeAddAccount}
      title={t.account_add_title()}
    >
      <AddAccountScreen flow={flow} />
    </FlowDialog>
  );
};

export default AddAccountDialog;
