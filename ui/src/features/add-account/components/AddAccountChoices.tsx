import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { BackupMode } from '@sunkwi/steam-kit/features/backup/backup.constants';
import { openBackup } from '@sunkwi/steam-kit/features/backup/backup.store';
import { type GuardFlowType, useGuardFlow } from '@sunkwi/steam-kit/features/steam-guard/guard-flow.store';
import { LoginPurpose } from '@sunkwi/steam-kit/features/steam-guard/steam-guard.constants';
import Note from '@sunkwi/steam-kit/primitives/note';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import {
  Archive,
  FileUp,
  Smartphone,
} from 'lucide-react';

import { useAppInfo } from '$api/app-info.store';
import { t } from '$i18n/i18n';

import { closeAddAccount } from '../add-account.store';
import AddAccountChoice from './AddAccountChoice';

const CODE_KEYS = [
  'format',
];

type AddAccountChoicesPropsType = {
  flow: GuardFlowType;
};

const AddAccountChoices = ({
  flow,
}: AddAccountChoicesPropsType) => {
  const {
    backup_extension: extension,
  } = useAppInfo();
  const disabled = useGuardFlow(flow, ({
    busy,
  }) => busy !== null);

  return (
    <>
      <Note className="mt-2.5"><MessageText content={t.account_add_description()} /></Note>
      <div className="mt-2.5 grid grid-cols-[repeat(auto-fit,minmax(--spacing(42.5),1fr))] gap-2.5">
        <AddAccountChoice
          description={t.account_add_link_description()}
          disabled={disabled}
          icon={Smartphone}
          onClick={() => flow.login.begin(LoginPurpose.LINK)}
          title={t.account_add_link_title()}
        />
        <AddAccountChoice
          description={t.account_add_mafile_description()}
          disabled={disabled}
          icon={FileUp}
          onClick={flow.importing.begin}
          title={rich(t.account_add_mafile_title, {
            format: '.maFile',
          }, CODE_KEYS)}
        />
        <AddAccountChoice
          description={t.account_add_backup_description()}
          disabled={disabled}
          icon={Archive}
          onClick={() => openBackup({
            mode: BackupMode.IMPORT,
            onImported: closeAddAccount,
            steamId: null,
          })}
          title={rich(t.account_add_backup_title, {
            format: `.${extension}`,
          }, CODE_KEYS)}
        />
      </div>
    </>
  );
};

export default AddAccountChoices;
