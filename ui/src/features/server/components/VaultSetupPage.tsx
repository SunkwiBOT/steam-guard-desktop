import MessageText from '@sunkwi/steam-kit/components/MessageText';
import VaultControls from '@sunkwi/steam-kit/features/vault/components/VaultControls';
import { VaultPlace } from '@sunkwi/steam-kit/features/vault/vault.constants';
import Notice, { NoticeVariant } from '@sunkwi/steam-kit/primitives/notice';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { TriangleAlert } from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import { t } from '$i18n/i18n';

import ServerPage from './ServerPage';

const VaultSetupPage = () => {
  const recovered = useSnapshot((snapshot) => snapshot.recovered_database);

  return (
    <ServerPage description={t.server_vault_description()} title={t.vault_offer_title()}>
      {recovered && (
        <Notice variant={NoticeVariant.WARNING}>
          <TriangleAlert className="shrink-0" size={15} />
          <span>
            <MessageText
              content={rich(t.startup_database_recovered, {
                backup: recovered,
              })}
            />
          </span>
        </Notice>
      )}
      <VaultControls place={VaultPlace.PAGE} />
    </ServerPage>
  );
};

export default VaultSetupPage;
