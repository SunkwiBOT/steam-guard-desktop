import SectionCard from '@sunkwi/steam-kit/components/SectionCard';
import UpdateScheduleSelect from '@sunkwi/steam-kit/features/settings/components/UpdateScheduleSelect';
import { Download } from 'lucide-react';

import { t } from '$i18n/i18n';

import { editSetting, useSetting } from '../settings-draft.store';

const UpdateScheduleCard = () => {
  const interval = useSetting('updateInterval');

  return interval && (
    <SectionCard icon={Download} title={t.updates_schedule_label()}>
      <UpdateScheduleSelect onChange={(chosen) => editSetting('updateInterval', chosen)} value={interval} />
    </SectionCard>
  );
};

export default UpdateScheduleCard;
