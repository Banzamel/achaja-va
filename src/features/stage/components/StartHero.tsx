// The band on top of Start: the greeting and the date, Achaja's state in one line (in the Classic
// style next to the mic orb), the command bar and the quick commands. In the Orzeł style it is the
// blue band of the design, with its curves.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { LookService } from '../../look/index.ts';
import { Hero } from './Hero.tsx';
import { QuickTiles } from './QuickTiles.tsx';
import { StageInput } from './StageInput.tsx';

// The evening greeting runs from 18:00 until 5:00 in the morning.
const EVENING_FROM = 18;
const MORNING_FROM = 5;

function greeting(): string {
  const hour = new Date().getHours();
  return hour < MORNING_FROM || hour >= EVENING_FROM ? 'side.evening' : 'side.morning';
}

function Curves() {
  return (
    <svg className="start-curves" viewBox="0 0 1100 240" preserveAspectRatio="xMaxYMid slice" aria-hidden="true">
      <g fill="none" strokeWidth="1.5">
        <path d="M760-10c0 70 40 96 100 96h250" />
        <path d="M980 250c10-90 40-130 130-140" />
        <path d="M690 250c60-20 40-150 130-260" />
      </g>
    </svg>
  );
}

export function StartHero() {
  const t = useT();
  const { lang } = useTranslator();
  const { look } = useStore(useService(LookService).store);
  const orzel = look?.style === 'orzel';
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  const today = new Date().toLocaleDateString(locale, { weekday: 'long', day: 'numeric', month: 'long' });
  return (
    <section className="start-hero glass">
      {orzel ? <Curves /> : null}
      {orzel ? null : <Hero />}
      <div className="start-ask">
        <div className="start-greeting">
          <h1>
            {t(greeting())} {t('side.what_today')}
          </h1>
          <span>{today}</span>
        </div>
        {orzel ? <Hero compact /> : null}
        <StageInput />
        <QuickTiles />
      </div>
    </section>
  );
}
