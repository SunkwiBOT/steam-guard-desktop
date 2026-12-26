import { FormErrorCode } from '@sunkwi/steam-kit/constants/form-errors.constants';
import { SERVER_UNREACHABLE } from '@sunkwi/steam-kit/constants/http.constants';

import { ErrorCode } from '$bindings/ErrorCode';
import { ServerErrorCode } from '$bindings/ServerErrorCode';

const ONE_AUTHENTICATOR_FILE = 'ONE_AUTHENTICATOR_FILE';

export const UiErrorCode = {
  ...FormErrorCode,
  ...ErrorCode,
  ...ServerErrorCode,
  ONE_AUTHENTICATOR_FILE,
  SERVER_UNREACHABLE,
} as const;

export type UiErrorCodeType =
  | ErrorCode |
  FormErrorCode |
  ServerErrorCode |
  typeof ONE_AUTHENTICATOR_FILE |
  typeof SERVER_UNREACHABLE;
