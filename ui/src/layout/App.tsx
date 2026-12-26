import AppRoot from '@sunkwi/steam-kit/components/AppRoot';
import type { ReactNode } from 'react';

import { queryClient } from '$api/query-client';
import { t } from '$i18n/i18n';
import { useLocale } from '$i18n/locale.store';

type AppPropsType = {
  children: ReactNode;
};

const App = ({
  children,
}: AppPropsType) => {
  const locale = useLocale();

  return (
    <AppRoot
      locale={locale}
      queryClient={queryClient}
      toastsLabel={t.toasts_region({}, {
        locale,
      })}
    >
      {children}
    </AppRoot>
  );
};

export default App;
