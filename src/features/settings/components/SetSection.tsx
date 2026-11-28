// A group of settings with a title; "collapsed" sections (rarely changed things) open on a click.
import type { ReactNode } from 'react';

interface Props {
  title: string;
  children: ReactNode;
  collapsed?: boolean;
  aside?: ReactNode;
}

export function SetSection({ title, children, collapsed, aside }: Props) {
  if (collapsed) {
    return (
      <details className="set-section">
        <summary className="set-title">{title}</summary>
        <div className="set-rows">{children}</div>
      </details>
    );
  }
  return (
    <section className="set-section">
      <div className="set-title">
        <span>{title}</span>
        {aside}
      </div>
      <div className="set-rows">{children}</div>
    </section>
  );
}
