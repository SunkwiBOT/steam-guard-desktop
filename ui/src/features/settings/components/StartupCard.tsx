import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import SettingToggle from '@sunkwi/steam-kit/components/SettingToggle';
import SettingNote from '@sunkwi/steam-kit/features/settings/components/SettingNote';
import { loadTray, useStartupStore } from '@sunkwi/steam-kit/features/settings/startup.store';
import { Power } from 'lucide-react';
import { useEffect } from 'react';

import { t } from '$i18n/i18n';

import { editSetting, useSetting } from '../settings-draft.store';

const StartupCard = () => {
  const available = useStartupStore((store) => store.autostart?.available);
  const autostart = useSetting('autostart');
  const closeToTray = useSetting('closeToTray');
  const trayShown = useStartupStore((store) => store.trayShown);
  const quits = closeToTray === false || !trayShown;

  useEffect(() => void loadTray(), []);

  return (
    <SectionCard icon={Power} title={t.settings_startup_title()}>
      <SettingToggle
        checked={autostart === true}
        disabled={!available}
        label={t.settings_autostart_label()}
        onChange={(enabled) => {
          editSetting('autostart', enabled);
        }}
      />
      {available === false && <SettingNote>{t.settings_autostart_unavailable()}</SettingNote>}
      <SettingToggle
        checked={quits}
        disabled={!trayShown}
        label={t.settings_close_quit_label()}
        onChange={(enabled) => {
          editSetting('closeToTray', !enabled);
        }}
      />
      {!trayShown && <SettingNote>{t.settings_close_no_tray()}</SettingNote>}
      <SettingNote>
        {quits ? t.settings_close_quit_description() : t.settings_close_tray_description()}
      </SettingNote>
    </SectionCard>
  );
};

export default StartupCard;
