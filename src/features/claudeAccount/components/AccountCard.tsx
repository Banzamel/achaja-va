// The head of the Claude tab: the signed-in account, its plan and organisation, and the plan's usage bars.
// Achaja's own account (not the terminal's) also gets a button that opens a terminal to sign it in.
import { commands } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import type { ClaudeState } from '../ClaudeService.ts';
import { UsageBars } from './UsageBars.tsx';

export function AccountCard({ claude, onRefresh }: { claude: ClaudeState; onRefresh: () => void }) {
  const t = useT();
  const { lang } = useTranslator();
  const account = claude.account;
  const subtitle = [
    account?.own ? t('claude.own') : '',
    account?.plan ? `Claude ${account.plan}` : '',
    account?.org ?? '',
    claude.usageError ? t('claude.usage_err', { error: claude.usageError }) : '',
  ]
    .filter(Boolean)
    .join(' · ');
  const placeholder = claude.loadedAt ? t('claude.acct_none') : t('claude.loading');
  return (
    <div className="card">
      <div className="card-head">
        <span className="card-title grow">{account?.email || placeholder}</span>
        {account?.own ? (
          <Button variant="key" onClick={() => void commands.claudeLogin()}>
            {account.logged_in ? t('claude.switch') : t('claude.login')}
          </Button>
        ) : null}
        <Button variant="key" onClick={onRefresh}>
          {t('btn.refresh')}
        </Button>
      </div>
      <div className="muted small">{subtitle}</div>
      <UsageBars windows={claude.usage} lang={lang} />
    </div>
  );
}
