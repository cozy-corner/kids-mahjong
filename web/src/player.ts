// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { hide, show } from './fadein';
import type * as wire from './generated/mahjong_wasm';
import { t, type Dictionary } from './i18n';
import { mianzi } from './mianzi';
import type { Pai } from './pai';
import { clearSelector, modified, setSelector } from './selector';

type Button = keyof Dictionary['button'];
type Mianzi = Extract<wire.Reply, { fulou: string } | { gang: string }>;

function mianzi_of(reply: Mianzi): string {
  return 'gang' in reply ? reply.gang : reply.fulou;
}

function button_of(m: string): 'chi' | 'peng' | 'gang' {
  const nn = m.replaceAll('0', '5').match(/\d/g)!;
  if (nn.length === 4) return 'gang';
  return nn.every((n) => n === nn[0]) ? 'peng' : 'chi';
}

export class Player {
  private readonly _node: { button: HTMLElement; mianzi: HTMLElement; dapai: HTMLElement };
  private readonly _mianzi: (m: string) => HTMLElement;
  private _show_button = false;
  private _discarded = false;
  private _callback?: (reply: wire.Reply) => void;
  private _tap?: () => void;
  private _skip?: AbortController;
  private readonly _root: HTMLElement;

  constructor(root: HTMLElement, pai: Pai) {
    this._root = root;
    this._node = {
      button: root.querySelector('.player-button')!,
      mianzi: root.querySelector('.select-mianzi')!,
      dapai: root.querySelector('.shoupai.main .bingpai')!,
    };
    this._mianzi = mianzi(pai);
    this._node.dapai.addEventListener('click', (ev) => this._tap_dapai(ev.target as Element));
    root.addEventListener('click', () => this._tap?.());
    this.clear_handler();
  }

  action(msg: wire.Msg, replies: wire.Reply[]): Promise<wire.Reply> {
    return new Promise((resolve) => {
      this._callback = resolve;
      if ('hule' in msg || 'pingju' in msg || 'jieju' in msg) {
        // 結果が出る前や、前の画面を閉じた2度目のタップは受けない
        setTimeout(() => {
          this._tap = () => this.callback(replies[0]);
          const result = this._root.querySelectorAll<HTMLElement>(
            ':scope > .hule-dialog:not(.hide), :scope > .summary:not(.hide)',
          );
          setSelector([...result], 'dialog', { focus: 0, role: false });
        }, 400);
      } else if (replies.length === 1) {
        this.callback(replies[0]);
      } else if ('zimo' in msg || 'gangzimo' in msg) {
        this._action_zimo(replies);
      } else if ('fulou' in msg) {
        this.select_dapai(replies.flatMap((r) => ('dapai' in r ? [String(r.dapai)] : [])));
      } else {
        this._action_dapai(replies);
      }
    });
  }

  callback(reply: wire.Reply): void {
    this.clear_handler();
    this._discarded = 'dapai' in reply;
    const callback = this._callback;
    this._callback = undefined;
    callback?.(reply);
  }

  clear_handler(): void {
    this.clear_button();
    this.clear_mianzi();
    this.clear_dapai();
    clearSelector('dialog');
    this._tap = undefined;
  }

  set_button(type: Button, callback: () => void): void {
    const el = this._node.button.querySelector<HTMLElement>(`.${type}`)!;
    el.textContent = t().button[type];
    if (type === 'cansel') el.setAttribute('aria-label', t().cansel_label);
    el.onclick = callback;
    show(el);
    this._show_button = true;
  }

  show_button(callback: () => void): void {
    if (!this._show_button) return callback();
    const handler = () => {
      this.clear_button();
      callback();
    };
    this.set_button('cansel', handler);
    this._tap = handler;
    show(this._node.button);
    const buttons = [...this._node.button.querySelectorAll<HTMLElement>('.button:not(.hide)')];
    setSelector(buttons, 'button', { focus: -1 });
    this._skip = new AbortController();
    window.addEventListener(
      'keydown',
      (ev) => {
        if (ev.key === 'Escape' && !modified(ev) && !ev.repeat) handler();
      },
      { signal: this._skip.signal },
    );
  }

  clear_button(): void {
    clearSelector('button');
    this._skip?.abort();
    this._node.button.querySelectorAll('.button').forEach(hide);
    hide(this._node.button);
    this._tap = undefined;
    this._show_button = false;
  }

  select_mianzi(replies: Mianzi[]): void {
    this.clear_button();
    this._node.mianzi.replaceChildren(
      ...replies.map((reply) => {
        const el = this._mianzi(mianzi_of(reply));
        el.onclick = () => this.callback(reply);
        return el;
      }),
    );
    show(this._node.mianzi);
    setSelector([...this._node.mianzi.querySelectorAll<HTMLElement>('.mianzi')], 'mianzi', { focus: null });
  }

  clear_mianzi(): void {
    clearSelector('mianzi');
    hide(this._node.mianzi);
  }

  select_dapai(dapai: string[]): void {
    for (const p of dapai) {
      const tile = `.pai[data-pai="${p.slice(0, 2)}"]`;
      const selector = p[2] === '_' ? `.zimo ${tile}` : `:scope > ${tile}`;
      for (const pai of this._node.dapai.querySelectorAll<HTMLElement>(selector)) {
        pai.dataset.dapai = p;
        if (p.endsWith('*')) pai.classList.add('blink');
      }
    }
    const tiles = [...this._node.dapai.querySelectorAll<HTMLElement>('.pai[data-dapai]')];
    setSelector(tiles, 'dapai', { focus: -1 });
  }

  clear_dapai(): void {
    clearSelector('dapai');
    for (const pai of this._node.dapai.querySelectorAll<HTMLElement>('.pai[data-dapai]')) {
      delete pai.dataset.dapai;
      pai.classList.remove('blink');
    }
  }

  private _tap_dapai(target: Element): void {
    const pai = target.closest<HTMLElement>('.pai[data-dapai]');
    if (!pai) return;
    const dapai = pai.dataset.dapai!;
    pai.classList.add('dapai');
    this.callback({ dapai });
  }

  private _set_mianzi_button(type: 'chi' | 'peng' | 'gang', replies: Mianzi[]): void {
    if (!replies.length) return;
    const callback =
      replies.length === 1 ? () => this.callback(replies[0]) : () => this.select_mianzi(replies);
    this.set_button(type, callback);
  }

  private _action_zimo(replies: wire.Reply[]): void {
    const hule = replies.find((r) => 'hule' in r);
    if (hule) this.set_button('zimo', () => this.callback(hule));
    const daopai = replies.find((r) => 'daopai' in r);
    if (daopai) this.set_button('pingju', () => this.callback(daopai));
    this._set_mianzi_button(
      'gang',
      replies.filter((r) => 'gang' in r) as Mianzi[],
    );

    const all = replies.flatMap((r) => ('dapai' in r ? [String(r.dapai)] : []));
    const lizhi = all.filter((p) => p.endsWith('*'));
    const dapai = all.filter((p) => !p.endsWith('*'));
    if (lizhi.length) {
      this.set_button('lizhi', () => {
        this.clear_handler();
        this.select_dapai(lizhi);
      });
    }
    this.show_button(() =>
      dapai.length === 1 ? this.callback({ dapai: dapai[0] }) : this.select_dapai(dapai),
    );
  }

  private _action_dapai(replies: wire.Reply[]): void {
    const none = replies.find((r) => !Object.keys(r).length)!;
    const daopai = replies.find((r) => 'daopai' in r);
    const hule = replies.find((r) => 'hule' in r);
    if (daopai) this.set_button('daopai', () => this.callback(none));
    if (hule) this.set_button('rong', () => this.callback(hule));
    const fulou = replies.filter((r) => 'fulou' in r) as Mianzi[];
    for (const type of ['chi', 'peng', 'gang'] as const) {
      this._set_mianzi_button(
        type,
        fulou.filter((r) => button_of(mianzi_of(r)) === type),
      );
    }
    const show_button = () => this.show_button(() => this.callback(daopai ?? none));
    if (this._discarded) setTimeout(show_button, 500);
    else show_button();
  }
}
