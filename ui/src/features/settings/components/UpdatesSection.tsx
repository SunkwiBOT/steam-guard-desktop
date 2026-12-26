import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import SettingsCards from '@sunkwi/steam-kit/features/settings/components/SettingsCards';
import LastUpdateCheck from '@sunkwi/steam-kit/features/updates/components/LastUpdateCheck';
import UpdateActions from '@sunkwi/steam-kit/features/updates/components/UpdateActions';
import UpdateSource from '@sunkwi/steam-kit/features/updates/components/UpdateSource';
import UpdateStatus from '@sunkwi/steam-kit/features/updates/components/UpdateStatus';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import { Download, ExternalLink } from 'lucide-react';

import { useAppInfo } from '$api/app-info.store';
import { host } from '$api/host';
import { openRepository } from '$api/repository';
import { useSnapshot } from '$api/snapshot.queries';
import ServerUpdateText from '$features/server/components/ServerUpdateText';
import { t } from '$i18n/i18n';

const UpdatesSection = () => {
  const {
    repository,
    version,
  } = useAppInfo();
  const savedCheckAt = useSnapshot(({
    settings,
  }) => settings.last_update_check_at) ?? null;

  return (
    <SettingsCards>
      <SectionCard className="col-span-full" icon={Download} title={t.settings_updates_title()}>
        <SettingNote>
          {t.updates_installed_version()}
          {' '}
          <strong>{version ? `v${version}` : t.common_unknown()}</strong>
        </SettingNote>
        {host.updates && <SettingNote><UpdateStatus /></SettingNote>}
        <SettingNote>
          {host.updates ? <LastUpdateCheck savedCheckAt={savedCheckAt} /> : <ServerUpdateText />}
        </SettingNote>
        <div className="mt-1 flex flex-wrap gap-2">
          {host.updates && <UpdateActions />}
          <Button
            icon={ExternalLink}
            iconSize={14}
            onClick={() => void openRepository()}
            size={ButtonSize.DEFAULT}
            variant={ButtonVariant.DEFAULT}
          >
            {t.project_open_action()}
          </Button>
        </div>
        {host.updates && (
          <SettingNote>
            <UpdateSource onOpen={() => void openRepository()} repository={repository} />
          </SettingNote>
        )}
      </SectionCard>
    </SettingsCards>
  );
};

export default UpdatesSection;
