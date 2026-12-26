import { MANIFEST_NAME } from '@sunkwi/steam-kit/constants/files.constants';
import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import { createErrorTexts } from '@sunkwi/steam-kit/utils/errors.utils';
import { kitErrorMessages } from '@sunkwi/steam-kit/utils/kit-errors.utils';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';

import { host } from '$api/host';
import { SERVER_PASSWORD_MIN_CHARS } from '$bindings/ServerPassword';
import { UiErrorCode, type UiErrorCodeType } from '$constants/errors.constants';
import { t } from '$i18n/i18n';

const messages: Record<UiErrorCodeType, () => MessageType> = {
  ...kitErrorMessages(t),
  [UiErrorCode.ACCOUNT_NAME_REQUIRED]: () => t.error_account_name_required(),
  [UiErrorCode.BACKUP_FILE_REQUIRED]: () => t.error_backup_file_required(),
  [UiErrorCode.BACKUP_MANIFEST_MISSING]: () =>
    rich(
      host.localFolders ? t.error_backup_manifest_missing : t.error_server_manifest_missing,
      {
        manifest: MANIFEST_NAME,
      },
      [
        'manifest',
      ],
    ),
  [UiErrorCode.ONE_AUTHENTICATOR_FILE]: () => t.error_one_authenticator_file(),
  [UiErrorCode.PROFILE_UNAVAILABLE]: () => t.error_profile_unavailable(),
  [UiErrorCode.TOO_MANY_ATTEMPTS]: () => t.error_steam_rate_limited(),
  [UiErrorCode.VAULT_PASSWORD_TOO_SHORT]: () =>
    rich(t.error_vault_password_too_short, {
      count: SERVER_PASSWORD_MIN_CHARS,
    }),

  [UiErrorCode.CROSS_SITE_REQUEST]: () => t.error_unknown_error(),
  [UiErrorCode.HOST_NOT_ALLOWED]: () => t.error_unknown_error(),
  [UiErrorCode.INVALID_REQUEST]: () => t.error_unknown_error(),
  [UiErrorCode.NOT_FOUND]: () => t.error_unknown_error(),
  [UiErrorCode.SERVER_UNREACHABLE]: () => t.error_server_unreachable(),
  [UiErrorCode.UNAUTHORIZED]: () => t.error_unknown_error(),
  [UiErrorCode.WRONG_SERVER_PASSWORD]: () => t.error_wrong_server_password(),
};

export const {
  errorMessage,
  resolveErrorCode,
} = createErrorTexts(messages, UiErrorCode.UNKNOWN_ERROR);
