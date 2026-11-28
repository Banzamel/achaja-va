// One mail account: name, address, server, password (empty keeps the saved one), encryption and
// port (993 for SSL, 143 for STARTTLS), the name and signature for replies; Test before OK.
import { useState } from 'react';
import { finishAccount, portFor, resultsText } from '../../../core/settings/form.ts';
import type { AccountForm } from '../../../core/settings/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Field } from '../../../shared/ui/Field.tsx';
import { SelectField } from '../../../shared/ui/SelectField.tsx';
import { TextArea } from '../../../shared/ui/TextArea.tsx';

interface Props {
  account: AccountForm;
  onOk: (account: AccountForm) => void;
  onCancel: () => void;
}

export function AccountDialog({ account, onOk, onCancel }: Props) {
  const t = useT();
  const [draft, setDraft] = useState(account);
  const [status, setStatus] = useState('');
  const set = (patch: Partial<AccountForm>) => setDraft((current) => ({ ...current, ...patch }));
  const test = async () => {
    if (!finishAccount(draft)) return setStatus(t('set.need_host'));
    setStatus(t('set.testing'));
    const results = await commands.mailTest(draft).catch((e) => [[false, errorMessage(e)]] as [boolean, string][]);
    setStatus(resultsText(results));
  };
  const ok = () => {
    const done = finishAccount(draft);
    if (done) onOk(done);
    else setStatus(t('set.need_host'));
  };
  return (
    <div className="modal-backdrop">
      <div className="modal card wide" role="dialog">
        <div className="card-title">{t('set.acc_title')}</div>
        <div className="page-grid">
          <Field label={t('set.acc_name')} value={draft.name} onChange={(name) => set({ name })} />
          <Field label={t('set.acc_user')} value={draft.user} onChange={(user) => set({ user })} />
          <Field label={t('set.acc_host')} value={draft.host} onChange={(host) => set({ host })} />
          <Field
            label={t('set.acc_pass')}
            type="password"
            value={draft.password}
            placeholder={draft.has_password ? '••••••' : ''}
            onChange={(password) => set({ password })}
          />
          <SelectField
            label={t('set.acc_sec')}
            value={draft.security}
            options={['ssl', 'starttls'].map((value) => ({ value, label: value }))}
            onChange={(security) => set({ security, port: portFor(security) })}
          />
          <Field
            label={t('set.acc_port')}
            value={String(draft.port)}
            onChange={(text) => set({ port: Number(text.replace(/\D/g, '')) || 0 })}
            className="narrow"
          />
          <Field
            label={t('set.acc_display')}
            value={draft.display_name}
            onChange={(display_name) => set({ display_name })}
          />
          <div />
          <div className="span2">
            <TextArea
              label={t('set.acc_sig')}
              rows={3}
              value={draft.signature}
              onChange={(signature) => set({ signature })}
            />
          </div>
        </div>
        <pre className="muted status">{status}</pre>
        <div className="modal-buttons">
          <Button onClick={() => void test()}>{t('set.test')}</Button>
          <span className="grow" />
          <Button variant="accent" onClick={ok}>
            {t('btn.ok')}
          </Button>
          <Button onClick={onCancel}>{t('set.cancel')}</Button>
        </div>
      </div>
    </div>
  );
}
