// Settings, inside the panel that slides in from the right: the sections as tabs on top, the page
// (rows of name + control), and Save at the bottom. The first run walks the same pages in order
// with a summary at the end, then Save returns to the conversation and the listener starts.
import { useEffect } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { SettingsService } from '../SettingsService.ts';
import { ModelNotice } from './ModelNotice.tsx';
import { PageBody } from './PageBody.tsx';

const SAVED_SHOWN_MS = 4000;

export function SettingsView({ onClose }: { onClose: (saved: boolean) => void }) {
  const t = useT();
  const service = useService(SettingsService);
  const modal = useService(ModalService);
  const { form, index, status } = useStore(service.store);
  useEffect(() => {
    void service.load();
  }, [service]);
  if (!form) return <div className="settings-loading" />;
  const pages = service.pages();
  const page = pages[index] ?? 'general';
  const wizard = !form.editing;
  const last = index === pages.length - 1;
  const save = async () => {
    if (!(await service.save())) return;
    if (!wizard) {
      service.setStatus(`✓ ${t('set.saved')}`);
      window.setTimeout(() => service.setStatus(''), SAVED_SHOWN_MS);
    } else {
      await modal.alert(t('set.saved'), t('btn.ok'));
      onClose(true);
    }
  };
  return (
    <div className="settings">
      <nav className="set-tabs" aria-label={t('set.title')}>
        {pages.map((name, i) => (
          <button
            type="button"
            key={name}
            className={`set-tab ${i === index ? 'on' : ''}`}
            onClick={() => service.go(i)}
          >
            {wizard ? `${i + 1}. ` : ''}
            {t(`set.${name}`)}
          </button>
        ))}
      </nav>
      <div className="settings-notice">
        <ModelNotice />
      </div>
      <PageBody page={page} />
      <div className="settings-nav">
        <span className="set-saved">{status}</span>
        <span className="grow" />
        {wizard && index > 0 ? <Button onClick={() => service.go(index - 1)}>{t('set.back')}</Button> : null}
        {wizard && !last ? (
          <Button variant="primary" onClick={() => service.go(index + 1)}>
            {t('set.next')} ›
          </Button>
        ) : (
          <Button variant="primary" onClick={() => void save()}>
            {wizard ? t('set.save') : t('set.save_changes')}
          </Button>
        )}
      </div>
    </div>
  );
}
