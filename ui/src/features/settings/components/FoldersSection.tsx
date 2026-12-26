import SharedFoldersSection from '@sunkwi/steam-kit/features/settings/components/FoldersSection';

import { host } from '$api/host';
import { t } from '$i18n/i18n';

const FoldersSection = () => (
  <SharedFoldersSection
    description={host.server ? t.server_folder_description() : t.folder_settings_description()}
    managedLabel={null}
  />
);

export default FoldersSection;
