import MessageText from '@sunkwi/steam-kit/components/MessageText';

import { host } from '$api/host';
import { Installation } from '$bindings/Installation';
import { t } from '$i18n/i18n';

const ServerUpdateText = () => (
  <MessageText
    content={host.installation === Installation.HOME_ASSISTANT
      ? t.server_update_home_assistant()
      : t.server_update_docker()}
  />
);

export default ServerUpdateText;
