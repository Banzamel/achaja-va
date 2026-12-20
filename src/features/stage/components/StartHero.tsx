// The top of the Start screen: a band with the mic orb and Achaja's state on one side, the
// greeting, the command bar and the quick commands on the other.
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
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

export function StartHero() {
  const t = useT();
  const { lang } = useTranslator();
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  const today = new Date().toLocaleDateString(locale, { weekday: 'long', day: 'numeric', month: 'long' });
  return (
    <section className="start-hero glass">
      <Hero />
      <div className="start-ask">
        <div className="start-greeting">
          <h1>
            {t(greeting())} {t('side.what_today')}
          </h1>
          <span>{today}</span>
        </div>
        <StageInput />
        <QuickTiles />
      </div>
    </section>
  );
}
