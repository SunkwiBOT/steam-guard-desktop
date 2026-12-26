import MessageText from '@sunkwi/steam-kit/components/MessageText';
import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import SettingToggle from '@sunkwi/steam-kit/components/SettingToggle';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import { Eye } from 'lucide-react';

import { t } from '$i18n/i18n';

import { editSetting, useSetting } from '../settings-draft.store';

const PrivacyCard = () => {
  const blurCodes = useSetting('blurCodes');
  const showAccountNames = useSetting('showAccountNames');
  const showSteamIds = useSetting('showSteamIds');

  return (
    <SectionCard icon={Eye} title={t.settings_privacy_title()}>
      <SettingToggle
        checked={showAccountNames === true}
        label={t.settings_privacy_show_login_names()}
        onChange={(enabled) => {
          editSetting('showAccountNames', enabled);
        }}
      />
      <SettingNote>{t.settings_privacy_description()}</SettingNote>
      <SettingToggle
        checked={blurCodes === true}
        label={t.settings_privacy_blur_codes()}
        onChange={(enabled) => {
          editSetting('blurCodes', enabled);
        }}
      />
      <SettingNote>{t.settings_privacy_blur_description()}</SettingNote>
      <SettingToggle
        checked={showSteamIds === false}
        label={t.settings_privacy_hide_ids()}
        onChange={(enabled) => {
          editSetting('showSteamIds', !enabled);
        }}
      />
      <SettingNote><MessageText content={t.settings_privacy_ids_description()} /></SettingNote>
    </SectionCard>
  );
};

export default PrivacyCard;
