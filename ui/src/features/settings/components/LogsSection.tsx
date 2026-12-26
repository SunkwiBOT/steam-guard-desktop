import SharedLogsSection from '@sunkwi/steam-kit/features/settings/components/LogsSection';

import { t } from '$i18n/i18n';

const LogsSection = () => <SharedLogsSection openFolderLabel={t.logs_open_folder()} />;

export default LogsSection;
