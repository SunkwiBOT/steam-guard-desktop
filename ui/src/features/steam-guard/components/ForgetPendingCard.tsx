import PanelCard from '@sunkwi/steam-kit/components/PanelCard';
import PanelTitle, { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import type { GuardSlotPropsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';
import { Lock } from 'lucide-react';

import { t } from '$i18n/i18n';

import ForgetAccount from './ForgetAccount';

type ForgetPendingCardPropsType = GuardSlotPropsType;

const ForgetPendingCard = ({
  account,
  flow,
}: ForgetPendingCardPropsType) => (
  <PanelCard>
    <PanelTitle icon={Lock} iconSize={PanelIcon.NORMAL}>{t.guard_security_title()}</PanelTitle>
    <ForgetAccount account={account} flow={flow} />
  </PanelCard>
);

export default ForgetPendingCard;
