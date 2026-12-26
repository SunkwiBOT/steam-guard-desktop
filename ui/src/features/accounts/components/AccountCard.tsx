import Avatar from '@sunkwi/steam-kit/components/Avatar';
import CopyButton from '@sunkwi/steam-kit/components/CopyButton';
import FolderGlyph from '@sunkwi/steam-kit/components/FolderGlyph';
import { codeCopyKey, copyGuardCode } from '@sunkwi/steam-kit/features/steam-guard/copy-code.utils';
import { openGuardDialog } from '@sunkwi/steam-kit/features/steam-guard/guard-dialog.store';
import ContextMenu, { ContextMenuContent, ContextMenuTrigger } from '@sunkwi/steam-kit/primitives/context-menu';
import type { FolderLookType } from '@sunkwi/steam-kit/types/people.types';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import { tintStyle } from '@sunkwi/steam-kit/utils/folder-style.utils';
import {
  Lock,
  LogIn,
  ShieldCheck,
} from 'lucide-react';
import type { KeyboardEvent } from 'react';

import type { AccountDto } from '$bindings/AccountDto';
import { CARD } from '$components/common/card.styles';
import CardBadge from '$components/common/CardBadge';
import { t } from '$i18n/i18n';

import AccountMenu from './AccountMenu';
import AccountStatus from './AccountStatus';

const AVATAR_SIZE = 56;
const BADGE_ICON_SIZE = 14;
const HINT_ICON_SIZE = 12;

type AccountCardPropsType = {
  account: AccountDto;
  folder: FolderLookType | null;
  locked: boolean;
};

const AccountCard = ({
  account,
  folder,
  locked,
}: AccountCardPropsType) => {
  const {
    color,
    display_name: name,
    has_tokens: signedIn,
    pending,
    steam_id: steamId,
  } = account;
  // ! A locked vault reports no session for any account: whether one is needed is unknown until it opens.
  const signInNeeded = !locked && !pending && !signedIn;

  const open = (): void => openGuardDialog(steamId, {
    signIn: false,
  });

  const openWithKeyboard = (event: KeyboardEvent): void => {
    if (event.target === event.currentTarget && event.key === 'Enter') {
      event.preventDefault();
      open();
    }
  };

  return (
    <ContextMenu>
      <ContextMenuTrigger asChild={true}>
        <div
          aria-label={name}
          className={cn(CARD, 'cursor-pointer')}
          data-slot="account-card"
          data-tooltip={t.account_card_tooltip()}
          onClick={open}
          onKeyDown={openWithKeyboard}
          role="group"
          tabIndex={0}
        >
          {color && (
            <span
              aria-hidden="true"
              className="absolute inset-y-0 left-0 w-1"
              style={{
                background: color,
              }}
            />
          )}
          {folder && (
            <CardBadge
              className="left-2 text-primary"
              data-tooltip={folder.name}
              style={{
                ...tintStyle(folder.color),
                borderColor: folder.color ?? undefined,
              }}
            >
              <FolderGlyph folder={folder} size={BADGE_ICON_SIZE} />
            </CardBadge>
          )}
          {pending && (
            <span
              className={cn(
                'absolute top-2 rounded-full border border-warning-border bg-warning px-1.75 py-px text-micro font-bold text-warning-foreground uppercase',
                folder ? 'left-9' : 'left-2',
              )}
            >
              {t.account_pending()}
            </span>
          )}
          {locked && (
            <CardBadge className="right-2 text-muted-foreground" data-tooltip={t.account_locked_hint()}>
              <Lock size={BADGE_ICON_SIZE} />
            </CardBadge>
          )}
          {!locked && !pending && (
            <CopyButton
              action={() => copyGuardCode(steamId)}
              className="absolute top-2 right-2 rounded-full border-border-strong bg-panel text-foreground opacity-0 transition-opacity duration-120 group-focus-within:opacity-100 group-hover:opacity-100 group-data-open:opacity-100 hover:border-primary focus-visible:opacity-100 pointer-coarse:opacity-100"
              copyKey={codeCopyKey(steamId)}
              icon={ShieldCheck}
              label={t.guard_code_copy()}
            />
          )}
          <Avatar className={cn('mt-1', locked && 'opacity-70')} person={account} size={AVATAR_SIZE} />
          <span className="w-full truncate font-semibold text-strong" data-tooltip={name}>{name}</span>
          <div className="mt-auto flex min-h-10 w-full flex-col items-center justify-end gap-1.5">
            <AccountStatus locked={locked} pending={pending} steamId={steamId} />
          </div>
          <span
            className="inline-flex min-h-5 max-w-full items-center gap-1 text-caption whitespace-nowrap text-caution"
            data-tooltip={signInNeeded ? t.account_sign_in_tooltip() : undefined}
          >
            {signInNeeded && (
              <>
                <LogIn className="shrink-0" size={HINT_ICON_SIZE} />
                {t.account_sign_in_hint()}
              </>
            )}
          </span>
        </div>
      </ContextMenuTrigger>
      <ContextMenuContent><AccountMenu locked={locked} steamId={steamId} /></ContextMenuContent>
    </ContextMenu>
  );
};

export default AccountCard;
