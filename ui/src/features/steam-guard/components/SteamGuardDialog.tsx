import GuardDialog from '@sunkwi/steam-kit/features/steam-guard/components/GuardDialog';
import type { GuardSlotsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';

import AccountFacts from './AccountFacts';
import AccountPlace from './AccountPlace';
import ForgetAccount from './ForgetAccount';
import ForgetPendingCard from './ForgetPendingCard';
import ProfileCard from './ProfileCard';

const SLOTS: GuardSlotsType = {
  facts: AccountFacts,
  pending: ForgetPendingCard,
  place: AccountPlace,
  profile: ProfileCard,
  security: ForgetAccount,
};

const SteamGuardDialog = () => <GuardDialog slots={SLOTS} />;

export default SteamGuardDialog;
