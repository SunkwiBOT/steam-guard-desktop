import { createEventChannel } from '@sunkwi/steam-kit/api/event-channel.utils';
import { chooseFiles, saveFile } from '@sunkwi/steam-kit/api/files.utils';
import { post, send } from '@sunkwi/steam-kit/api/http.utils';
import { MANIFEST_NAME } from '@sunkwi/steam-kit/constants/files.constants';
import { HTTP_NO_CONTENT, HttpMethod } from '@sunkwi/steam-kit/constants/http.constants';
import type { TransportType } from '@sunkwi/steam-kit/types/transport.types';

import { PickKind } from '$bindings/PickKind';
import { UiErrorCode } from '$constants/errors.constants';

import type { AppCommandsType, AppEventsType } from './commands.types';
import {
  restart,
  sameSession,
  whileSignedIn,
} from './session';

type BrowserCommandsType = {
  [Name in keyof AppCommandsType]?: (args: AppCommandsType[Name]['args']) => Promise<AppCommandsType[Name]['result']>;
};

const run = async <Name extends keyof AppCommandsType>(
  command: Name,
  args?: AppCommandsType[Name]['args'],
): Promise<AppCommandsType[Name]['result']> => {
  const response = await whileSignedIn(post(`api/command/${command}`, args));

  return response.status === HTTP_NO_CONTENT ? null : response.json();
};

// ! An encrypted `.maFile` needs the `manifest.json` saved beside it: a page cannot read the
// folder of a chosen file, so both are chosen together.
const pickFile: BrowserCommandsType['steam_guard_pick_file'] = async ({
  kind,
}) => {
  const chosen = await chooseFiles(kind === PickKind.MAFILE);

  if (chosen.length === 0) {
    return null;
  }

  const [
    file,
    ...others
  ] = chosen.filter(({
    name,
  }) => name !== MANIFEST_NAME);
  const manifest = chosen.find(({
    name,
  }) => name === MANIFEST_NAME);

  if (!file) {
    throw new Error(UiErrorCode.BACKUP_FILE_REQUIRED);
  }

  if (others.length > 0) {
    throw new Error(UiErrorCode.ONE_AUTHENTICATOR_FILE);
  }

  const form = new FormData();

  form.append('file', file);

  if (manifest) {
    form.append('manifest', manifest);
  }

  await whileSignedIn(send(`api/upload?kind=${kind}`, {
    body: form,
    method: HttpMethod.POST,
  }));

  return file.name;
};

const exportBackup: BrowserCommandsType['steam_guard_export_backup'] = async (args) => {
  const response = await whileSignedIn(post('api/export', args));
  const disposition = response.headers.get('content-disposition') ?? '';
  const name = /filename="([^"]+)"/.exec(disposition)?.[1];

  saveFile(await response.blob(), name ?? '');

  return Number(response.headers.get('x-exported-accounts'));
};

const openProjectPage: BrowserCommandsType['open_url'] = async () => {
  const {
    repository,
  } = await run('app_info');

  window.open(repository, '_blank', 'noopener,noreferrer');

  return null;
};

const browserCommands: BrowserCommandsType = {
  open_url: openProjectPage,
  steam_guard_export_backup: exportBackup,
  steam_guard_pick_file: pickFile,
};

export const createServerTransport = (): TransportType<AppCommandsType, AppEventsType> => ({
  invoke: (command, args) => browserCommands[command]?.(args) ?? run(command, args),
  listen: createEventChannel<AppEventsType>({
    missed: 'state-changed',
    path: 'api/events',
    restart,
    sameSession,
  }).listen,
});
