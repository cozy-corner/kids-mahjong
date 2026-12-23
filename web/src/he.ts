// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { t } from './i18n';
import type { Pai } from './pai';

function lizhi(pai: HTMLElement): HTMLElement {
  const el = document.createElement('span');
  el.className = 'lizhi';
  el.setAttribute('aria-label', t().say_text.lizhi);
  el.append(pai);
  return el;
}

export class He {
  private readonly _chouma: HTMLElement;
  private readonly _dapai: HTMLElement;

  constructor(
    root: HTMLElement,
    private readonly _pai: Pai,
    private readonly _he: string[],
  ) {
    this._chouma = root.querySelector('.chouma')!;
    this._dapai = root.querySelector('.dapai')!;
  }

  redraw(): this {
    this._chouma.setAttribute('aria-label', t().say_text.lizhi);
    this._dapai.setAttribute('aria-label', t().he);
    this._dapai.replaceChildren();
    this._chouma.classList.add('hide');
    let turned = false;
    let i = 0;
    for (const p of this._he) {
      if (p.includes('*')) {
        turned = true;
        this._chouma.classList.remove('hide');
      }
      if (/[+=-]/.test(p)) continue;

      const pai = this._pai(p);
      this._dapai.append(turned ? lizhi(pai) : pai);
      turned = false;

      i++;
      if (i < 6 * 3 && i % 6 === 0) {
        const el = document.createElement('span');
        el.className = 'break';
        this._dapai.append(el);
      }
    }
    return this;
  }

  dapai(p: string): this {
    const pai = this._pai(p);
    pai.classList.add('dapai');
    pai.setAttribute('aria-live', 'assertive');
    if (p[2] === '_') pai.classList.add('mopai');
    this._dapai.append(p.includes('*') ? lizhi(pai) : pai);
    return this;
  }
}
