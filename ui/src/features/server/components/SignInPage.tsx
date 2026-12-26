import FormError from '@sunkwi/steam-kit/components/FormError';
import PasswordInput, { PasswordAutoComplete } from '@sunkwi/steam-kit/components/PasswordInput';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import { DialogFooter } from '@sunkwi/steam-kit/primitives/dialog';
import FieldLabel from '@sunkwi/steam-kit/primitives/field-label';
import { LogIn } from 'lucide-react';
import {
  type SubmitEvent,
  useId,
  useState,
} from 'react';

import { signIn } from '$api/session';
import { APP_NAME } from '$constants/app.constants';
import { UiErrorCode, type UiErrorCodeType } from '$constants/errors.constants';
import { t } from '$i18n/i18n';
import { errorMessage, resolveErrorCode } from '$utils/errors.utils';

import ServerPage from './ServerPage';

const SignInPage = () => {
  const id = useId();
  const [
    password,
    setPassword,
  ] = useState('');
  const [
    busy,
    setBusy,
  ] = useState(false);
  const [
    error,
    setError,
  ] = useState<UiErrorCodeType | null>(null);

  const submit = async (event: SubmitEvent): Promise<void> => {
    event.preventDefault();
    setBusy(true);
    setError(null);

    try {
      await signIn(password);
    } catch (e: unknown) {
      setError(resolveErrorCode(e));
      setBusy(false);
    }
  };

  return (
    <ServerPage description={t.server_login_description()} title={APP_NAME}>
      <form className="flex flex-col gap-2" onSubmit={(event) => void submit(event)}>
        <FieldLabel asChild={true}><label htmlFor={`${id}-password`}>{t.server_password_label()}</label></FieldLabel>
        <PasswordInput
          aria-describedby={error ? `${id}-error` : undefined}
          aria-invalid={error === UiErrorCode.WRONG_SERVER_PASSWORD}
          autoComplete={PasswordAutoComplete.CURRENT}
          disabled={busy}
          id={`${id}-password`}
          label={t.server_password_label()}
          onChange={setPassword}
          value={password}
        />
        <FormError id={`${id}-error`} message={error && errorMessage(error)} />
        <DialogFooter>
          <Button
            busy={busy}
            busyLabel={t.guard_login_pending()}
            className="w-full"
            disabled={!password}
            icon={LogIn}
            size={ButtonSize.DEFAULT}
            submit={true}
            variant={ButtonVariant.PRIMARY}
          >
            {t.guard_login_action()}
          </Button>
        </DialogFooter>
      </form>
    </ServerPage>
  );
};

export default SignInPage;
