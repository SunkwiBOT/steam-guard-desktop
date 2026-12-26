import MessageText from '@sunkwi/steam-kit/components/MessageText';
import PanelCard from '@sunkwi/steam-kit/components/PanelCard';
import PanelTitle, { PanelIcon } from '@sunkwi/steam-kit/components/PanelTitle';
import ActionRow from '@sunkwi/steam-kit/features/steam-guard/components/ActionRow';
import { useGuardFlow } from '@sunkwi/steam-kit/features/steam-guard/guard-flow.store';
import type { GuardSlotPropsType } from '@sunkwi/steam-kit/features/steam-guard/guard-slots.types';
import { GuardAction } from '@sunkwi/steam-kit/features/steam-guard/steam-guard.constants';
import Button, { ButtonSize, ButtonVariant } from '@sunkwi/steam-kit/primitives/button';
import Note from '@sunkwi/steam-kit/primitives/note';
import { relativeDate } from '@sunkwi/steam-kit/utils/format.utils';
import { rich } from '@sunkwi/steam-kit/utils/messages.utils';
import { RefreshCw, UserRound } from 'lucide-react';

import { useSnapshot } from '$api/snapshot.queries';
import { refreshProfile } from '$features/accounts/accounts.actions';
import { t } from '$i18n/i18n';

type ProfileCardPropsType = GuardSlotPropsType;

const ProfileCard = ({
  account: {
    steam_id: steamId,
  },
  flow,
}: ProfileCardPropsType) => {
  const busy = useGuardFlow(flow, (state) => state.busy);
  const fetchedAt = useSnapshot(({
    accounts,
  }) => accounts.find((account) => account.steam_id === steamId)?.profile_fetched_at);

  return (
    <PanelCard>
      <PanelTitle icon={UserRound} iconSize={PanelIcon.NORMAL}>{t.profile_title()}</PanelTitle>
      <Note>
        <MessageText
          content={fetchedAt
            ? rich(t.profile_fetched, {
                when: relativeDate(fetchedAt),
              })
            : t.profile_never_fetched()}
        />
      </Note>
      <ActionRow>
        <Button
          busy={busy === GuardAction.REFRESH}
          busyLabel={t.common_refreshing()}
          disabled={busy !== null}
          icon={RefreshCw}
          onClick={() => void flow.session.run(GuardAction.REFRESH, () => refreshProfile(steamId))}
          size={ButtonSize.DEFAULT}
          variant={ButtonVariant.DEFAULT}
        >
          {t.profile_refresh_action()}
        </Button>
      </ActionRow>
    </PanelCard>
  );
};

export default ProfileCard;
