// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import type * as wire from './generated/mahjong_wasm';
import { t } from './i18n';
import type { Pai } from './pai';

export class Shan {
  constructor(
    private readonly _root: HTMLElement,
    private readonly _pai: Pai,
    private readonly _shan: wire.Shan,
  ) {}

  redraw(): this {
    this._indicators('.baopai', t().baopai, this._shan.baopai);
    this._indicators('.fubaopai', t().fubaopai, this._shan.fubaopai ?? []);
    return this.update();
  }

  update(): this {
    const paishu = this._root.querySelector('.paishu');
    if (paishu) paishu.textContent = `${t().paishu}: ${this._shan.paishu}`;
    return this;
  }

  private _indicators(selector: string, label: string, tiles: string[]): void {
    const el = this._root.querySelector(selector);
    if (!el) return;
    el.setAttribute('aria-label', label);
    el.replaceChildren(...Array.from({ length: 5 }, (_, i) => this._pai(tiles[i] ?? '_')));
  }
}
