import Fact from '@sunkwi/steam-kit/components/Fact';
import AccountIdentity from '@sunkwi/steam-kit/features/steam-guard/components/AccountIdentity';
import SteamIdentifiers from '@sunkwi/steam-kit/features/steam-guard/components/SteamIdentifiers';
import type { GuardSlotPropsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';

import { t } from '$i18n/i18n';

type AccountFactsPropsType = Pick<GuardSlotPropsType, 'account'>;

const AccountFacts = ({
  account,
}: AccountFactsPropsType) => (
  <div className="grid grid-cols-2 gap-2 max-xs:grid-cols-1">
    <Fact label={t.guard_login_name_label()}><AccountIdentity account={account} /></Fact>
    <SteamIdentifiers account={account} />
  </div>
);

export default AccountFacts;
