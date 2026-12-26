import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import type { ComponentProps } from 'react';

type CardHintPropsType = ComponentProps<'span'>;

const CardHint = ({
  children,
  className,
  ...props
}: CardHintPropsType) => (
  <span {...props} className={cn('flex min-h-5.5 flex-col justify-center text-caption text-muted-foreground', className)}>
    <span className="[&_svg]:mr-1 [&_svg]:inline [&_svg]:align-[-0.125em]">{children}</span>
  </span>
);

export default CardHint;
