// Questions and messages over the window (quit?, delete?, about): one at a time, answered with a
// promise. Replaces the Python windows' message boxes. `more` is a longer text (e.g. the original
// message behind a summary) that stays folded until asked for.
import { Store } from '../../lib/Store.ts';

export interface ModalButton {
  label: string;
  value: boolean;
  accent?: boolean;
}

export interface ModalState {
  open: boolean;
  text: string;
  more: string;
  buttons: ModalButton[];
}

export class ModalService {
  readonly store = new Store<ModalState>({ open: false, text: '', more: '', buttons: [] });
  private resolve: ((value: boolean) => void) | null = null;

  private show(text: string, buttons: ModalButton[], more = ''): Promise<boolean> {
    this.resolve?.(false);
    this.store.set({ open: true, text, more, buttons });
    return new Promise((resolve) => {
      this.resolve = resolve;
    });
  }

  confirm(text: string, yes: string, no: string, more = ''): Promise<boolean> {
    const buttons = [
      { label: no, value: false },
      { label: yes, value: true, accent: true },
    ];
    return this.show(text, buttons, more);
  }

  alert(text: string, ok: string): Promise<boolean> {
    return this.show(text, [{ label: ok, value: true, accent: true }]);
  }

  answer(value: boolean) {
    this.store.set({ open: false });
    const resolve = this.resolve;
    this.resolve = null;
    resolve?.(value);
  }
}
