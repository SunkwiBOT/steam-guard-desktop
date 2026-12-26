import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import type { ComponentProps } from 'react';

type CardBadgePropsType = Omit<ComponentProps<'span'>, 'aria-hidden'>;

const CardBadge = ({
  className,
  ...props
}: CardBadgePropsType) => (
  <span
    {...props}
    aria-hidden="true"
    className={cn('absolute top-2 inline-flex size-5.5 items-center justify-center rounded-full border border-border-strong bg-panel', className)}
  />
);

export default CardBadge;
