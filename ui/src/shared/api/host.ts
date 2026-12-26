import { Installation } from '$bindings/Installation';

// ! Written into the page by the server (`guard-server/src/routes/page.rs`), absent from the
// desktop window.
const written = document.querySelector<HTMLMetaElement>('meta[name="server-installation"]');
const installation = Object.values(Installation).find((value) => value === written?.content) ?? null;
const desktop = installation === null;

// ! The companion apps of Home Assistant name themselves there.
const companionApp = !desktop && navigator.userAgent.includes('Home Assistant/');

type HostType = {
  companionApp: boolean;
  installation: Installation | null;
  localFolders: boolean;
  plainBackup: boolean;
  plainVault: boolean;
  server: boolean;
  startup: boolean;
  updates: boolean;
};

export const host: HostType = {
  companionApp,
  installation,
  localFolders: desktop,
  plainBackup: desktop,
  plainVault: desktop,
  server: !desktop,
  startup: desktop,
  updates: desktop,
};
