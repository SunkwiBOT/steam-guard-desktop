import VaultLockCountdown from '@sunkwi/steam-kit/features/vault/components/VaultLockCountdown';
import { useVault, useVaultLocksAt } from '@sunkwi/steam-kit/features/vault/vault.queries';
import { openVaultDialog } from '@sunkwi/steam-kit/features/vault/vault.store';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import {
  Lock,
  LockOpen,
  type LucideIcon,
  ShieldOff,
  TriangleAlert,
} from 'lucide-react';

import type { VaultStatusDto } from '$bindings/VaultStatusDto';
import { t } from '$i18n/i18n';

enum VaultState {
  DAMAGED = 'DAMAGED',
  LOCKED = 'LOCKED',
  OPEN = 'OPEN',
  UNPROTECTED = 'UNPROTECTED',
}

type VaultLookType = {
  className: string;
  icon: LucideIcon;
  label: () => string;
};

const LOOKS: Readonly<Record<VaultState, VaultLookType>> = {
  [VaultState.DAMAGED]: {
    className: 'text-caution',
    icon: TriangleAlert,
    label: () => t.footer_vault_error(),
  },
  [VaultState.LOCKED]: {
    className: 'text-muted-foreground',
    icon: Lock,
    label: () => t.footer_vault_locked(),
  },
  [VaultState.OPEN]: {
    className: 'text-positive',
    icon: LockOpen,
    label: () => t.footer_vault_unlocked(),
  },
  [VaultState.UNPROTECTED]: {
    className: 'text-caution',
    icon: ShieldOff,
    label: () => t.footer_vault_unprotected(),
  },
};

const stateOf = ({
  encrypted,
  error,
  locked,
}: VaultStatusDto): VaultState => {
  if (error) {
    return VaultState.DAMAGED;
  }

  if (locked) {
    return VaultState.LOCKED;
  }

  return encrypted ? VaultState.OPEN : VaultState.UNPROTECTED;
};

const VaultStateButton = () => {
  const vault = useVault();
  const locksAt = useVaultLocksAt();
  const {
    className,
    icon: Icon,
    label,
  } = LOOKS[stateOf(vault)];

  return (
    <button
      className={cn(
        'ml-auto inline-flex min-h-6.5 items-center gap-1.5 rounded-md border border-transparent px-2 py-1 text-note font-bold whitespace-nowrap hover:border-border-strong hover:bg-surface-hover-deep hover:text-bright max-sm:text-end max-sm:whitespace-normal',
        className,
      )}
      data-slot="state-button"
      data-tooltip={vault.locked ? t.vault_unlock_action() : t.vault_settings_action()}
      onClick={() => openVaultDialog()}
      type="button"
    >
      <Icon size={14} />
      <span>{label()}</span>
      {!vault.locked && locksAt !== null && (
        <span className="font-normal text-muted-foreground tabular-nums">
          {'· '}
          <VaultLockCountdown locksAt={locksAt} />
        </span>
      )}
    </button>
  );
};

export default VaultStateButton;
