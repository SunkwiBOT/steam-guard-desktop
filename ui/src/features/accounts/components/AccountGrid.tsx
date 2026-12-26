import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { filterAccounts } from '@sunkwi/steam-kit/features/accounts/account-search.utils';
import LeaveFolderCard from '@sunkwi/steam-kit/features/folders/components/LeaveFolderCard';
import { useFolders, useOpenedFolder } from '@sunkwi/steam-kit/features/folders/folders.queries';
import { useVaultReady } from '@sunkwi/steam-kit/features/vault/vault.queries';

import { useSnapshot } from '$api/snapshot.queries';
import { CARD } from '$components/common/card.styles';
import CardIcon from '$components/common/CardIcon';
import FolderCard from '$features/folders/components/FolderCard';
import { t } from '$i18n/i18n';

import { useAccountsStore } from '../accounts.store';
import AccountCard from './AccountCard';
import EmptyAccounts from './EmptyAccounts';

const AccountGrid = () => {
  const shown = useSnapshot(({
    accounts,
    settings,
  }) => ({
    accounts,
    codesHidden: settings.blur_codes,
    scope: settings.search_scope,
  }));
  const locked = !useVaultReady();
  const folders = useFolders();
  const openedFolder = useOpenedFolder();
  const search = useAccountsStore((store) => store.search);

  if (!shown) {
    return null;
  }

  const {
    accounts,
    codesHidden,
    scope,
  } = shown;
  const searching = search.trim() !== '';
  const inside = openedFolder !== null;
  const shownFolders = searching || inside ? [] : folders;
  const shownAccounts = filterAccounts(accounts, {
    folderId: openedFolder?.id ?? null,
    scope,
    search,
  }).sort((left, right) => left.display_name.localeCompare(right.display_name));
  const folderOf = new Map(inside
    ? []
    : folders.map((folder) => [
        folder.id,
        folder,
      ]));
  const leavable = inside && !searching;

  if (shownAccounts.length > 0 || shownFolders.length > 0 || leavable) {
    return (
      <div
        className="grid auto-rows-fr grid-cols-[repeat(auto-fill,minmax(--spacing(42),1fr))] items-start gap-2.5 pb-2"
        data-codes-hidden={codesHidden || undefined}
        data-slot="account-grid"
      >
        {shownFolders.map((folder) => <FolderCard folder={folder} key={folder.id} />)}
        {leavable && <LeaveFolderCard className={CARD} frame={CardIcon} />}
        {shownAccounts.map((account) => (
          <AccountCard
            account={account}
            folder={folderOf.get(account.folder_id ?? '') ?? null}
            key={account.steam_id}
            locked={locked}
          />
        ))}
      </div>
    );
  }

  return accounts.length === 0
    ? <EmptyAccounts />
    : <p className="p-7 text-center text-muted-foreground"><MessageText content={t.accounts_search_empty()} /></p>;
};

export default AccountGrid;
