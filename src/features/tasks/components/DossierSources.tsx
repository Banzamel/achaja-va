// Where the knowledge about an issue comes from: its description, comments, files and Slack
// messages, newest first, each with its link.
import type { ReactNode } from 'react';
import { shortTime, type Dossier } from '../../../core/tasks/dossier.ts';
import { commands } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <details className="dossier-section">
      <summary>{title}</summary>
      {children}
    </details>
  );
}

function Entry({ head, text, url }: { head: string; text: string; url?: string }) {
  const t = useT();
  return (
    <div className="dossier-entry">
      <small className="muted">{head}</small>
      {text ? <p>{text}</p> : null}
      {url ? (
        <button type="button" className="task-link" onClick={() => void commands.openUrl(url)}>
          {t('know.open_link')} ↗
        </button>
      ) : null}
    </div>
  );
}

export function DossierSources({ dossier }: { dossier: Dossier }) {
  const t = useT();
  const { lang } = useTranslator();
  const { description, comments, files, messages } = dossier;
  const when = (at: string | number) => shortTime(at, lang === 'en' ? 'en-GB' : 'pl-PL');
  const head = (...parts: string[]) => parts.filter(Boolean).join(' · ');
  return (
    <>
      {description ? (
        <Section title={t('know.description')}>
          <p>{description}</p>
        </Section>
      ) : null}
      {comments.length ? (
        <Section title={`${t('know.comments')} (${comments.length})`}>
          {comments.toReversed().map((comment) => (
            <Entry key={comment.id} head={head(comment.author, when(comment.at))} text={comment.text} />
          ))}
        </Section>
      ) : null}
      {files.length ? (
        <Section title={`${t('know.files')} (${files.length})`}>
          {files.map((file) => (
            <Entry
              key={`${file.name} ${file.at}`}
              head={head(file.kind, file.author, when(file.at))}
              text={file.name}
              url={file.url}
            />
          ))}
        </Section>
      ) : null}
      {messages.length ? (
        <Section title={`Slack (${messages.length})`}>
          {messages.toReversed().map((message) => (
            <Entry
              key={message.id}
              head={head(message.from, message.place, when(message.at), message.guessed ? t('know.guessed') : '')}
              text={message.text}
              url={message.link}
            />
          ))}
        </Section>
      ) : null}
    </>
  );
}
