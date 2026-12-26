import ColourSwatches from '@sunkwi/steam-kit/components/ColourSwatches';
import PanelCard from '@sunkwi/steam-kit/components/PanelCard';
import PanelTitle, { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import Select from '@sunkwi/steam-kit/components/Select';
import { moveToFolder, setAccountColour } from '@sunkwi/steam-kit/features/folders/folders.actions';
import { useFolders } from '@sunkwi/steam-kit/features/folders/folders.queries';
import { useGuardFlow } from '@sunkwi/steam-kit/features/steam-guard/guard-flow.store';
import type { GuardSlotPropsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';
import { Folder, Palette } from 'lucide-react';

import { t } from '$i18n/i18n';

const BLOCK = 'flex min-w-0 flex-col gap-1.5';

const NO_FOLDER = '';

type AccountPlacePropsType = GuardSlotPropsType;

const AccountPlace = ({
  account: {
    color,
    folder_id: folderId,
    steam_id: steamId,
  },
  flow,
}: AccountPlacePropsType) => {
  const folders = useFolders();
  const disabled = useGuardFlow(flow, ({
    busy,
  }) => busy !== null);
  const options = [
    {
      label: t.folder_none(),
      value: NO_FOLDER,
    },
    ...folders.map(({
      id,
      name,
    }) => ({
      label: name,
      value: id,
    })),
  ];

  return (
    <PanelCard>
      <div className={BLOCK}>
        <PanelTitle icon={Folder} iconSize={PanelIcon.NORMAL}>{t.folder_label()}</PanelTitle>
        <Select
          className="min-w-0"
          disabled={disabled}
          label={t.folder_label()}
          onChange={(value) => void moveToFolder(steamId, value || null, true)}
          options={options}
          placeholder={t.folder_none()}
          value={folderId ?? NO_FOLDER}
        />
      </div>
      <div className={BLOCK}>
        <PanelTitle icon={Palette} iconSize={PanelIcon.NORMAL}>{t.account_colour()}</PanelTitle>
        <ColourSwatches
          disabled={disabled}
          onChange={(colour) => setAccountColour(steamId, colour)}
          value={color}
        />
      </div>
    </PanelCard>
  );
};

export default AccountPlace;
