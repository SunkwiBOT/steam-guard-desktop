import MessageText from '@sunkwi/steam-kit/components/MessageText';
import useLiveCode from '@sunkwi/steam-kit/features/steam-guard/hooks/useLiveCode';

import CardHint from '$components/common/CardHint';
import { t } from '$i18n/i18n';
import { errorMessage } from '$utils/errors.utils';

import AccountCodeTimer from './AccountCodeTimer';

type AccountCodePropsType = {
  steamId: string;
};

const AccountCode = ({
  steamId,
}: AccountCodePropsType) => {
  const live = useLiveCode(steamId);

  if (!live) {
    return <CardHint>{t.guard_code_loading()}</CardHint>;
  }

  if ('error' in live) {
    return <CardHint className="text-error-foreground"><MessageText content={errorMessage(live.error)} /></CardHint>;
  }

  return (
    <>
      <span className="sr-only">{t.guard_code_label()}</span>
      <span
        className="-mr-1 font-mono text-code leading-none font-bold tracking-code text-strong in-data-codes-hidden:blur-code in-data-idle:blur-code"
        data-slot="account-code"
      >
        {live.code}
      </span>
      <AccountCodeTimer period={live.period} steamId={steamId} />
    </>
  );
};

export default AccountCode;
