import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import { DialogFooter } from '@sunkwi/steam-kit/primitives/dialog';
import { RefreshCw } from 'lucide-react';

import { restart } from '$api/session';
import { APP_NAME } from '$constants/app.constants';
import { t } from '$i18n/i18n';
import { errorMessage } from '$utils/errors.utils';

import ServerPage from './ServerPage';

type ServerErrorPagePropsType = {
  error: unknown;
};

const ServerErrorPage = ({
  error,
}: ServerErrorPagePropsType) => (
  <ServerPage description={errorMessage(error)} title={APP_NAME}>
    <DialogFooter>
      <Button
        className="w-full"
        icon={RefreshCw}
        onClick={restart}
        size={ButtonSize.DEFAULT}
        variant={ButtonVariant.PRIMARY}
      >
        {t.common_retry()}
      </Button>
    </DialogFooter>
  </ServerPage>
);

export default ServerErrorPage;
