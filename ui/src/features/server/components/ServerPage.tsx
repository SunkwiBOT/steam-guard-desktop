import MessageText from '@sunkwi/steam-kit/components/MessageText';
import { DialogText } from '@sunkwi/steam-kit/primitives/dialog';
import type { MessageType } from '@sunkwi/steam-kit/types/messages.types';
import type { ReactNode } from 'react';

import { APP_ICON } from '$constants/app.constants';

type ServerPagePropsType = {
  children: ReactNode;
  description: MessageType;
  title: string;
};

const ServerPage = ({
  children,
  description,
  title,
}: ServerPagePropsType) => (
  <main className="grid h-full place-items-center-safe overflow-auto p-4">
    <section className="flex w-full max-w-100 flex-col gap-3.5 rounded-lg border bg-panel p-5">
      <h1 className="flex min-w-0 items-center gap-3 text-title/title font-bold text-strong">
        <img alt="" className="size-8.5" draggable={false} src={APP_ICON} />
        {title}
      </h1>
      <DialogText><MessageText content={description} /></DialogText>
      {children}
    </section>
  </main>
);

export default ServerPage;
