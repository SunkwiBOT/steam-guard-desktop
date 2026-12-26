import ImportStep from '@sunkwi/steam-kit/features/steam-guard/components/ImportStep';
import LinkStep from '@sunkwi/steam-kit/features/steam-guard/components/LinkStep';
import LoginStep from '@sunkwi/steam-kit/features/steam-guard/components/LoginStep';
import { type GuardFlowType, useGuardFlow } from '@sunkwi/steam-kit/features/steam-guard/guard-flow.store';
import { GuardScreen } from '@sunkwi/steam-kit/features/steam-guard/steam-guard.constants';

import AddAccountChoices from './AddAccountChoices';

type AddAccountScreenPropsType = {
  flow: GuardFlowType;
};

const AddAccountScreen = ({
  flow,
}: AddAccountScreenPropsType) => {
  switch (useGuardFlow(flow, (state) => state.screen)) {
    case GuardScreen.HOME:
      return <AddAccountChoices flow={flow} />;
    case GuardScreen.IMPORT:
      return <ImportStep account={null} flow={flow} />;
    case GuardScreen.LINK:
      return <LinkStep account={null} flow={flow} />;
    case GuardScreen.LOGIN:
      return <LoginStep account={null} flow={flow} />;
  }
};

export default AddAccountScreen;
