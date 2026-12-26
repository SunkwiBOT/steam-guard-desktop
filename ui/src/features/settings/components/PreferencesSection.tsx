import LanguageCard from '@sunkwi/steam-kit/features/settings/components/LanguageCard';
import SearchCard from '@sunkwi/steam-kit/features/settings/components/SearchCard';
import SettingsCards from '@sunkwi/steam-kit/features/settings/components/SettingsCards';

import { host } from '$api/host';

import { editSetting, useSetting } from '../settings-draft.store';
import PrivacyCard from './PrivacyCard';
import StartupCard from './StartupCard';
import UpdateScheduleCard from './UpdateScheduleCard';

const PreferencesSection = () => {
  const language = useSetting('language');
  const searchScope = useSetting('searchScope');

  return language && searchScope && (
    <SettingsCards>
      <LanguageCard onChange={(chosen) => editSetting('language', chosen)} value={language} />
      <SearchCard onChange={(scope) => editSetting('searchScope', scope)} value={searchScope} />
      {host.startup && <StartupCard />}
      <PrivacyCard />
      {host.updates && <UpdateScheduleCard />}
    </SettingsCards>
  );
};

export default PreferencesSection;
