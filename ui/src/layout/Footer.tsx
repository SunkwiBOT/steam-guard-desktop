import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { useVault } from '@sunkwi/steam-kit/features/vault/vault.queries';
import { measureFooter } from '@sunkwi/steam-kit/stores/window.store';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { tooltip } from '@sunkwi/steam-kit/utils/tooltip.utils';

import { useAppInfo } from '$api/app-info.store';
import { openRepository } from '$api/repository';
import VaultStateButton from '$features/vault/components/VaultStateButton';
import { t } from '$i18n/i18n';

const Footer = () => {
  const {
    name,
    version,
  } = useAppInfo();
  const {
    count,
  } = useVault();

  return (
    <footer
      className="flex items-center gap-2 border-t border-transparent px-3.5 pt-1.5 pb-2.5 max-sm:flex-wrap"
      ref={measureFooter}
    >
      <button
        className="rounded-lg border border-transparent px-1.5 py-0.5 text-caption text-muted-foreground tabular-nums hover:border-border hover:bg-surface hover:text-foreground hover:value-inherit"
        data-slot="state-button"
        onClick={() => void openRepository()}
        ref={tooltip(rich(t.footer_project_link, {
          name,
          version,
        }))}
        type="button"
      >
        <strong>{`v${version}`}</strong>
      </button>
      <span className="text-caption text-muted-foreground">
        <MessageText
          content={t.accounts_count({
            count,
          })}
        />
      </span>
      <VaultStateButton />
    </footer>
  );
};

export default Footer;
