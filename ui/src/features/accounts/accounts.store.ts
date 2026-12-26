import { create } from 'zustand';

type AccountsStoreType = {
  search: string;
};

export const useAccountsStore = create<AccountsStoreType>(() => ({
  search: '',
}));

export const searchAccounts = (search: string): void => useAccountsStore.setState({
  search,
});
