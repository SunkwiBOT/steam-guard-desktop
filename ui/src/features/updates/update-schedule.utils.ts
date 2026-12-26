import { checkForUpdateIfDue } from '@sunkwi/steam-kit/features/updates/updates.store';

import { host } from '$api/host';
import { currentSnapshot } from '$api/snapshot.queries';

export const checkForUpdateOnSchedule = async (startup: boolean): Promise<void> => {
  const settings = currentSnapshot()?.settings;

  if (!host.updates || !settings) {
    return;
  }

  await checkForUpdateIfDue({
    interval: settings.update_interval,
    savedCheckAt: settings.last_update_check_at,
  }, startup);
};
