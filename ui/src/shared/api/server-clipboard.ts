import { copyInBrowser } from '@sunkwi/steam-kit/api/browser-clipboard.utils';

// ! The web view of Home Assistant's app on Apple devices accepts a copy and does nothing. Recent
// versions of the app put a `writeText` of their own over it, which does copy, during a press only.
const isAppleApp = navigator.userAgent.includes('Mobile/HomeAssistant');

const copyInAppleApp = async (text: Promise<string>): Promise<boolean> => {
  const value = await text;
  const {
    clipboard,
    userActivation,
  } = navigator as Partial<Navigator>;

  if (!clipboard || !Object.hasOwn(clipboard, 'writeText') || !userActivation?.isActive) {
    return false;
  }

  try {
    await clipboard.writeText(value);

    return true;
  } catch (e: unknown) {
    void e;

    return false;
  }
};

export const copyOnServerPage = (text: Promise<string>): Promise<boolean> => isAppleApp
  ? copyInAppleApp(text)
  : copyInBrowser(text);
