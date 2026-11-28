// The mail accounts (IMAP) as rows: name and address, Test, Edit, Remove; "Add" in the section's
// corner. Sorting the mail in the background is one switch above them.
import { useState } from 'react';
import { newAccount, resultsText } from '../../../core/settings/form.ts';
import type { AccountForm } from '../../../core/settings/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SettingsService } from '../SettingsService.ts';
import { AccountDialog } from './AccountDialog.tsx';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

export function MailAccounts() {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  const [editing, setEditing] = useState<{ index: number | null; account: AccountForm } | null>(null);
  const [status, setStatus] = useState<Record<number, string>>({});
  if (!form) return null;
  const accounts = form.mail.accounts;
  const setAccounts = (list: AccountForm[]) =>
    service.update((settings) => ({ ...settings, mail: { ...settings.mail, accounts: list } }));
  const save = (account: AccountForm) => {
    const index = editing?.index ?? null;
    const added = index === null;
    setAccounts(added ? [...accounts, account] : accounts.map((x, i) => (i === index ? account : x)));
    setEditing(null);
  };
  const test = async (i: number) => {
    setStatus((previous) => ({ ...previous, [i]: t('set.testing') }));
    const results = await commands
      .mailTest(accounts[i])
      .catch((e) => [[false, errorMessage(e)]] as [boolean, string][]);
    setStatus((previous) => ({ ...previous, [i]: resultsText(results).replace(/\n/g, ' · ') }));
  };
  const add = (
    <Button variant="key" onClick={() => setEditing({ index: null, account: newAccount() })}>
      + {t('set.add')}
    </Button>
  );
  return (
    <SetSection title={t('con.mail')} aside={add}>
      <SetRow label={t('con.mail_sort')} hint={t('con.mail_sort_hint')} disabled={!accounts.length}>
        <Toggle
          label={t('con.mail_sort')}
          checked={form.mail.enabled && accounts.length > 0}
          disabled={!accounts.length}
          onChange={(enabled) => service.update((settings) => ({ ...settings, mail: { ...settings.mail, enabled } }))}
        />
      </SetRow>
      {accounts.length ? null : <div className="set-empty">{t('con.mail_none')}</div>}
      {accounts.map((account, i) => (
        <SetRow
          key={`${account.key}${i}`}
          label={account.name || account.user}
          hint={status[i] || `${account.user} · ${account.host}`}
        >
          <div className="set-inline">
            <Button variant="key" onClick={() => void test(i)}>
              {t('set.test')}
            </Button>
            <Button variant="key" onClick={() => setEditing({ index: i, account: { ...account, password: '' } })}>
              {t('set.edit')}
            </Button>
            <Button
              variant="key"
              onClick={() => setAccounts(accounts.filter((_, j) => j !== i))}
              aria-label={t('set.remove')}
            >
              ✕
            </Button>
          </div>
        </SetRow>
      ))}
      {editing ? <AccountDialog account={editing.account} onOk={save} onCancel={() => setEditing(null)} /> : null}
    </SetSection>
  );
}
