// Questions and messages over the window (quit?, delete?, about): one at a time, answered with a
// promise. Replaces the Python windows' message boxes. `more` is a longer text (e.g. the original
// message behind a summary) that stays folded until asked for.
import { Store } from '../../lib/Store.ts';

export interface ModalButton {
  label: string;
  // what `choose` resolves to when this button is pressed
  value: string;
  accent?: boolean;
}

export interface ModalState {
  open: boolean;
  text: string;
  more: string;
  buttons: ModalButton[];
}

// The answer of Escape, of a window replaced by the next one, and of "no".
export const DISMISSED = '';
const YES = 'yes';

export class ModalService {
  readonly store = new Store<ModalState>({ open: false, text: '', more: '', buttons: [] });
  private resolve: ((value: string) => void) | null = null;

  // The pressed button's value, or DISMISSED.
  choose(text: string, buttons: ModalButton[], more = ''): Promise<string> {
    this.resolve?.(DISMISSED);
    this.store.set({ open: true, text, more, buttons });
    return new Promise((resolve) => {
      this.resolve = resolve;
    });
  }

  async confirm(text: string, yes: string, no: string, more = ''): Promise<boolean> {
    const buttons = [
      { label: no, value: DISMISSED },
      { label: yes, value: YES, accent: true },
    ];
    return (await this.choose(text, buttons, more)) === YES;
  }

  async alert(text: string, ok: string): Promise<boolean> {
    return (await this.choose(text, [{ label: ok, value: YES, accent: true }])) === YES;
  }

  answer(value: string) {
    this.store.set({ open: false });
    const resolve = this.resolve;
    this.resolve = null;
    resolve?.(value);
  }
}
