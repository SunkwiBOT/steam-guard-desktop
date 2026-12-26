import { Hourglass, Lock } from 'lucide-react';

import CardHint from '$components/common/CardHint';
import { t } from '$i18n/i18n';

import AccountCode from './AccountCode';

const ICON_SIZE = 12;

type AccountStatusPropsType = {
  locked: boolean;
  pending: boolean;
  steamId: string;
};

const AccountStatus = ({
  locked,
  pending,
  steamId,
}: AccountStatusPropsType) => {
  if (pending) {
    return (
      <CardHint>
        <Hourglass size={ICON_SIZE} />
        {t.account_pending_hint()}
      </CardHint>
    );
  }

  if (locked) {
    return (
      <CardHint>
        <Lock size={ICON_SIZE} />
        {t.account_locked_hint()}
      </CardHint>
    );
  }

  return <AccountCode steamId={steamId} />;
};

export default AccountStatus;
