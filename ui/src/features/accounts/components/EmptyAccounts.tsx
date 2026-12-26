import MessageText from '@sunkwi/steam-kit/components/MessageText';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import { Plus, ShieldCheck } from 'lucide-react';

import CardIcon from '$components/common/CardIcon';
import { openAddAccount } from '$features/add-account/add-account.store';
import { t } from '$i18n/i18n';

const ICON_SIZE = 30;

const EmptyAccounts = () => (
  <div className="m-auto flex max-w-105 flex-col items-center gap-2.5 p-7 text-center text-muted-foreground" data-slot="empty-accounts">
    <CardIcon className="mt-0 text-primary"><ShieldCheck size={ICON_SIZE} /></CardIcon>
    <h2 className="text-heading font-bold text-strong">{t.accounts_empty_title()}</h2>
    <p className="leading-normal"><MessageText content={t.accounts_empty()} /></p>
    <Button
      className="mt-1.5"
      icon={Plus}
      onClick={openAddAccount}
      size={ButtonSize.DEFAULT}
      variant={ButtonVariant.PRIMARY}
    >
      {t.account_add_title()}
    </Button>
  </div>
);

export default EmptyAccounts;
