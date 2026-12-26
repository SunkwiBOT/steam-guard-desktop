import { createAppInfo } from '@sunkwi/steam-kit/api/app-info.utils';

import type { AppInfoDto } from '$bindings/AppInfoDto';
import { APP_NAME } from '$constants/app.constants';

import { invoke } from './transport';

const UNKNOWN: AppInfoDto = {
  backup_extension: '',
  name: APP_NAME,
  repository: '',
  version: '',
};

export const {
  currentAppInfo,
  loadAppInfo,
  useAppInfo,
} = createAppInfo<AppInfoDto>({
  fetch: () => invoke('app_info'),
  unknown: UNKNOWN,
});
