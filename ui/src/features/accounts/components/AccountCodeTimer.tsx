import useCodeSeconds from '@sunkwi/steam-kit/features/steam-guard/hooks/useCodeSeconds';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';

const LAST_SECONDS = 5;

type AccountCodeTimerPropsType = {
  period: number;
  steamId: string;
};

const AccountCodeTimer = ({
  period,
  steamId,
}: AccountCodeTimerPropsType) => {
  const seconds = useCodeSeconds(steamId);

  return (
    <div aria-hidden="true" className="h-1 w-full overflow-hidden rounded-sm bg-track">
      <span
        className={cn('block h-full transition-[width] duration-1000 ease-linear', seconds <= LAST_SECONDS ? 'bg-warning-foreground' : 'bg-primary')}
        style={{
          width: `${(seconds / period * 100).toFixed(1)}%`,
        }}
      />
    </div>
  );
};

export default AccountCodeTimer;
