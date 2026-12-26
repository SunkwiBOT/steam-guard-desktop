import MessageText from '@sunkwi/steam-kit/components/MessageText';
import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import type { LucideIcon } from 'lucide-react';

const ICON_SIZE = 20;

type AddAccountChoicePropsType = {
  description: MessageType;
  disabled: boolean;
  icon: LucideIcon;
  onClick: () => void;
  title: MessageType;
};

const AddAccountChoice = ({
  description,
  disabled,
  icon: Icon,
  onClick,
  title,
}: AddAccountChoicePropsType) => (
  <button
    className="flex min-h-37.5 flex-col items-start gap-1.5 rounded-lg border bg-panel px-3.25 py-3 text-left text-note transition-[border-color,background-color] duration-120 outline-none hover:border-primary hover:bg-surface-hover focus-visible:inset-ring-2 focus-visible:inset-ring-ring disabled:opacity-45"
    data-slot="add-account-choice"
    disabled={disabled}
    onClick={onClick}
    type="button"
  >
    <span className="inline-flex size-9 items-center justify-center rounded-full bg-secondary text-primary"><Icon size={ICON_SIZE} /></span>
    <span className="text-body font-semibold text-strong"><MessageText content={title} /></span>
    <span className="leading-normal text-muted-foreground"><MessageText content={description} /></span>
  </button>
);

export default AddAccountChoice;
