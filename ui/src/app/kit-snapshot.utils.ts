import type { KitAccountType, KitSnapshotType } from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { remember } from '@sunkwi/steam-kit/utils/remember.utils';

import type { SnapshotType } from '$api/snapshot.queries';
import type { AccountDto } from '$bindings/AccountDto';

const kitAccount = remember((account: AccountDto): KitAccountType => ({
  ...account,
  has_authenticator: !account.pending,
  has_session: account.has_tokens,
}));

const kitAccounts = remember((accounts: readonly AccountDto[]) => accounts.map((account) => kitAccount(account)));

export const kitSnapshot = remember(({
  accounts,
  folders,
  masked,
  settings,
  vault,
  vault_locks_at: locksAt,
}: SnapshotType): KitSnapshotType => ({
  accounts: kitAccounts(accounts),
  folders,
  masked,
  steam_ids_visible: settings.show_steam_ids,
  vault,
  vault_locks_at: locksAt,
}));
