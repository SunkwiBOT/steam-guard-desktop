import FolderGlyph from '@sunkwi/steam-kit/components/FolderGlyph';
import MessageText from '@sunkwi/steam-kit/components/MessageText';
import FolderContextMenu from '@sunkwi/steam-kit/features/folders/components/FolderContextMenu';
import { openFolder } from '@sunkwi/steam-kit/features/folders/folders.store';
import type { KitFolderType } from '@sunkwi/steam-kit/types/kit-snapshot.types';
import { cn } from '@sunkwi/steam-kit/utils/css.utils';
import { tintStyle } from '@sunkwi/steam-kit/utils/folder-style.utils';

import { CARD } from '$components/common/card.styles';
import CardIcon from '$components/common/CardIcon';
import { t } from '$i18n/i18n';

const ICON_SIZE = 32;

type FolderCardPropsType = {
  folder: KitFolderType;
};

const FolderCard = ({
  folder,
}: FolderCardPropsType) => (
  <FolderContextMenu folder={folder}>
    <button
      className={cn(CARD, 'justify-start')}
      data-slot="folder-card"
      data-tooltip={t.folder_card_tooltip()}
      onClick={() => openFolder(folder.id)}
      type="button"
    >
      <CardIcon className="text-primary" style={tintStyle(folder.color)}><FolderGlyph folder={folder} size={ICON_SIZE} /></CardIcon>
      <span className="w-full font-semibold wrap-anywhere text-strong">{folder.name}</span>
      <span className="mt-auto flex min-h-5 max-w-full items-center justify-center gap-1 text-caption text-muted-foreground">
        <span>
          <MessageText
            content={t.accounts_count({
              count: folder.account_count,
            })}
          />
        </span>
      </span>
    </button>
  </FolderContextMenu>
);

export default FolderCard;
