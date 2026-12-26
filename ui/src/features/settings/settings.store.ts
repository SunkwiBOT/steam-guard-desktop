import { create } from 'zustand';

import { invoke } from '$api/transport';
import type { SettingsDto } from '$bindings/SettingsDto';

type SettingsStoreType = {
  defaults: SettingsDto | null;
};

export const useSettingsStore = create<SettingsStoreType>(() => ({
  defaults: null,
}));

export const loadDefaultSettings = async (): Promise<void> => useSettingsStore.setState({
  defaults: await invoke('default_settings'),
});
