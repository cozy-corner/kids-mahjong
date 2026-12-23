// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import type * as wire from './generated/mahjong_wasm';
import { t } from './i18n';
import { mianzi } from './mianzi';
import type { Pai } from './pai';

export class Shoupai {
  private readonly _bingpai: HTMLElement;
  private readonly _fulou: HTMLElement;

  constructor(
    private readonly _root: HTMLElement,
    private readonly _pai: Pai,
    private readonly _shoupai: wire.Shoupai,
  ) {
    this._bingpai = _root.querySelector('.bingpai')!;
    this._fulou = _root.querySelector('.fulou')!;
  }

  redraw(): this {
    const { bingpai, zimo, fulou } = this._shoupai;
    this._bingpai.setAttribute('aria-label', t().shoupai);
    this._bingpai.replaceChildren(...bingpai.map(this._pai));
    if (zimo) {
      const el = document.createElement('span');
      el.className = 'zimo';
      el.append(this._pai(zimo));
      this._bingpai.append(el);
    }
    this._fulou.replaceChildren(...fulou.map(mianzi(this._pai)));
    return this;
  }

  adjust(): this {
    const shoupai = this._root.offsetWidth;
    const fulou = this._fulou.offsetWidth;
    const overflow = this._bingpai.offsetWidth + fulou - shoupai;
    this._bingpai.style.marginLeft = fulou < shoupai && overflow > 0 ? `${-overflow}px` : '';
    return this;
  }

  dapai(p: string): this {
    const find = (selector: string) => this._bingpai.querySelector(selector);
    let dapai = find('.pai.dapai');
    if (!dapai && p[2] === '_') dapai = find('.zimo .pai');
    if (!dapai) {
      if (this._shoupai.bingpai.includes('_')) {
        const all = this._bingpai.querySelectorAll('.pai');
        dapai = all[Math.trunc(Math.random() * (all.length - 1))];
      } else {
        dapai = find(`.pai[data-pai="${p.slice(0, 2)}"]`);
      }
    }
    dapai?.classList.add('deleted');
    return this;
  }
}
