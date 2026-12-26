import { createDesktopTransport } from '@sunkwi/steam-kit/api/desktop-transport.utils';

import type { AppCommandsType, AppEventsType } from './commands.types';
import { host } from './host';
import { createServerTransport } from './server-transport';

export const {
  invoke,
  listen,
} = host.server
  ? createServerTransport()
  : createDesktopTransport<AppCommandsType, AppEventsType>();
