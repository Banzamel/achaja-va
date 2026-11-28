// The page of the current section / first-run step.
import type { ReactNode } from 'react';
import type { PageKey } from '../../../core/settings/types.ts';
import { GeneralPage } from '../pages/GeneralPage.tsx';
import { IntegrationsPage } from '../pages/IntegrationsPage.tsx';
import { NotificationsPage } from '../pages/NotificationsPage.tsx';
import { SummaryPage } from '../pages/SummaryPage.tsx';

const PAGES: Record<PageKey, () => ReactNode> = {
  general: GeneralPage,
  integrations: IntegrationsPage,
  notifications: NotificationsPage,
  summary: SummaryPage,
};

export function PageBody({ page }: { page: PageKey }) {
  const Page = PAGES[page];
  return (
    <div className="settings-body">
      <Page />
    </div>
  );
}
