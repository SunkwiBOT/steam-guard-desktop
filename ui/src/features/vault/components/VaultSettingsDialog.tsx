import VaultDialog from '@sunkwi/steam-kit/features/vault/components/VaultDialog';

import {
  cancelSettings,
  saveSettings,
  useSettingsState,
  useVaultLockSetting,
} from '$features/settings/settings-draft.store';

const VaultSettingsDialog = () => {
  const {
    dirty,
    saving,
  } = useSettingsState();
  const lock = useVaultLockSetting();

  return (
    <VaultDialog
      settings={lock && {
        draft: {
          dirty,
          onCancel: cancelSettings,
          onSave: () => void saveSettings(),
          saving,
        },
        lock,
      }}
    />
  );
};

export default VaultSettingsDialog;
