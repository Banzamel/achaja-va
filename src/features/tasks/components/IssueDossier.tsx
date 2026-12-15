// Everything Achaja knows about one Jira issue, in a window over the board: the summary, who waits
// for me, the next step, what was agreed, my notes, and the sources (folded). "Ask Achaja" goes on
// from here by voice.
import { useEffect, useState, type KeyboardEvent } from 'react';
import type { Dossier } from '../../../core/tasks/dossier.ts';
import { agoText } from '../../../core/today/today.ts';
import { commands } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { DossierSources } from './DossierSources.tsx';

const SECOND_MS = 1000;

function Lines({ title, lines }: { title: string; lines: string[] }) {
  if (!lines.length) return null;
  return (
    <div>
      <b>{title}</b>
      <ul className="dossier-lines">
        {lines.map((line, i) => (
          <li key={i}>{line}</li>
        ))}
      </ul>
    </div>
  );
}

function Overview({ dossier }: { dossier: Dossier }) {
  const t = useT();
  const { lang } = useTranslator();
  const ago = agoText(dossier.read_at, Date.now() / SECOND_MS, lang);
  return (
    <>
      <span className="muted small">
        {ago ? t('know.read', { ago }) : t('know.not_read')}
        {dossier.stale ? ` · ${t('know.stale')}` : ''}
      </span>
      {dossier.summary ? <p>{dossier.summary}</p> : null}
      {dossier.waiting ? <p className="task-waiting">⏳ {dossier.waiting}</p> : null}
      {dossier.next ? <p>➜ {dossier.next}</p> : null}
      <Lines title={t('know.decisions')} lines={dossier.decisions} />
      <Lines title={t('know.notes')} lines={dossier.notes.map((note) => note.text)} />
    </>
  );
}

export function IssueDossier({ issueKey, onClose }: { issueKey: string; onClose: () => void }) {
  const t = useT();
  const [dossier, setDossier] = useState<Dossier | null>(null);
  useEffect(() => {
    let shown = true;
    const take = (found: Dossier | null) => {
      if (!shown) return;
      if (found) setDossier(found);
      else onClose();
    };
    commands.issueDossier(issueKey).then(take, () => take(null));
    return () => {
      shown = false;
    };
    // the window is for one issue: it is mounted anew for another
  }, [issueKey]);

  const onKey = (e: KeyboardEvent) => {
    if (e.key !== 'Escape') return;
    // Esc here closes only this window, not the whole section
    e.stopPropagation();
    onClose();
  };
  const ask = () => {
    void commands.request(`type:${t('det.ask_issue', { key: issueKey })}`);
    onClose();
  };
  if (!dossier) return null;
  return (
    <div className="modal-backdrop" onKeyDown={onKey}>
      <div className="modal card wide dossier" role="dialog" aria-label={issueKey}>
        <div className="card-title">
          {dossier.key} {dossier.title}
        </div>
        <Overview dossier={dossier} />
        <DossierSources dossier={dossier} />
        <div className="modal-buttons">
          <Button onClick={ask}>{t('det.ask')}</Button>
          {dossier.url ? (
            <Button onClick={() => void commands.openUrl(dossier.url)}>{t('det.open_jira')}</Button>
          ) : null}
          <Button variant="accent" autoFocus onClick={onClose}>
            {t('btn.close')}
          </Button>
        </div>
      </div>
    </div>
  );
}
