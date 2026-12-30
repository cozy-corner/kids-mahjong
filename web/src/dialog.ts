// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import type { Viewpoint } from './board';
import { diff_text } from './diff_text';
import { hide, show } from './fadein';
import type * as wire from './generated/mahjong_wasm';
import { t } from './i18n';
import { mianzi } from './mianzi';
import type { Pai } from './pai';
import { Shan } from './shan';
import { Shoupai } from './shoupai';

const class_name = ['main', 'xiajia', 'duimian', 'shangjia'];

type Hule = Extract<wire.Msg, { hule: object }>['hule'];
type Pingju = Extract<wire.Msg, { pingju: object }>['pingju'];

function manguan_name(manguan: number): string {
  const { damanguan, sanbaiman, baiman, haneman, manguan: name } = t();
  if (manguan >= 4) return damanguan[Math.min(Math.floor(manguan / 4), damanguan.length) - 1];
  if (manguan >= 3) return sanbaiman;
  if (manguan >= 2) return baiman;
  if (manguan >= 1.5) return haneman;
  if (manguan >= 1) return name;
  return '';
}

function hudi_name(item: wire.HudiItem, tiles: string[], yaojiu?: boolean): string {
  const { hudi, hudi_gang, yaojiu: terminal, zhongzhang } = t();
  if (item !== 'Ankezi' && item !== 'FulouKezi' && item !== 'RongKezi') return hudi[item];
  const name = tiles.length === 4 && item !== 'RongKezi' ? hudi_gang[item] : hudi[item];
  return `${yaojiu ? terminal : zhongzhang} ${name}`;
}

export class HuleDialog {
  constructor(
    private readonly _root: HTMLElement,
    private readonly _pai: Pai,
    private readonly _viewpoint: Viewpoint = 0,
  ) {
    this.hide();
  }

  hule(hule: Hule, model: wire.Board): this {
    this._open('.hule', '.pingju', t().summary.hule);

    const shan = this._find('.hule .shan');
    (hule.fubaopai ? show : hide)(this._find('.hule .shan .fubaopai'));
    new Shan(shan, this._pai, model.shan!).redraw();
    new Shoupai(this._find('.hule .shoupai'), this._pai, hule.shoupai).redraw();
    this._hupai(hule);
    this._hudi(hule);
    this._find('.hule .jicun .changbang').textContent = String(model.changbang);
    this._find('.hule .jicun .lizhibang').textContent = String(model.lizhibang);
    this._find('.hule .jicun .b100').setAttribute('aria-label', t().changbang);
    this._find('.hule .jicun .b1000').setAttribute('aria-label', t().lizhibang);

    this._fenpei(hule.fenpei, model);
    return this;
  }

  pingju(pingju: Pingju, model: wire.Board): this {
    this._open('.pingju', '.hule', t().summary.pingju);
    this._find('.pingju').textContent = t().pingju[pingju.name];
    this._fenpei(pingju.fenpei, model);
    return this;
  }

  hide(): this {
    hide(this._root);
    return this;
  }

  private _open(shown: string, hidden: string, label: string): void {
    hide(this._find(hidden));
    show(this._find(shown));
    this._root.setAttribute('aria-label', label);
    show(this._root);
    this._root.scrollTop = 0;
  }

  private _hupai(hule: Hule): void {
    const rows = hule.hupai.map(({ name, fanshu, damanguan }) => {
      const row = document.createElement('tr');
      row.className = 'r_hupai';
      const value = damanguan ? '*'.repeat(damanguan) : `${fanshu} ${t().fanshu}`;
      row.append(this._cell('name', t().hupai[name]), this._cell('fanshu', value));
      return row;
    });

    const manguan = hule.defen / (hule.l === 0 ? 6 : 4) / 2000;
    const fu = hule.damanguan ? [] : [hule.fu, t().fu, hule.fanshu, t().fanshu];
    const text = [...fu, manguan_name(manguan), hule.defen, t().defen].filter(Boolean).join(' ');
    const row = document.createElement('tr');
    row.className = 'r_defen';
    const defen = this._cell('defen', text);
    defen.colSpan = 2;
    row.append(defen);

    this._find('.hule .hupai').replaceChildren(...rows, row);
  }

  private _hudi({ hudi, hudi_total, fu }: Hule): void {
    const rows = hudi.map(({ item, fu, tiles, hulepai, fulou, yaojiu }) => {
      const pai = tiles.map((p) => this._pai(p));
      if (hulepai !== undefined) pai[hulepai].classList.add('hulepai');
      const cell = this._cell('tiles', '');
      cell.append(...(fulou ? [mianzi(this._pai)(fulou)] : pai));
      const row = document.createElement('tr');
      row.append(cell, this._cell('name', hudi_name(item, tiles, yaojiu)), this._cell('fu', String(fu)));
      return row;
    });

    // 七対子は切り上げないので、合計の行は内訳の繰り返しになる
    if (hudi_total !== undefined && hudi[0]?.item !== 'Qiduizi') {
      // 1の位がある合計だけが切り上げ。鳴いて符がないロンの 20 → 30 は切り上げではない
      const up = hudi_total % 10 ? [t().roundup] : [];
      const before = hudi_total === fu ? [] : [hudi_total, '→', ...up];
      const row = document.createElement('tr');
      row.className = 'total';
      // 最後の数字を、各行の符と同じ列に置く
      row.append(
        this._cell('tiles', ''),
        this._cell('name', [t().total, ...before].join(' ')),
        this._cell('fu', String(fu)),
        this._cell('unit', t().fu),
      );
      rows.push(row);
    }

    this._find('.hule .hudi').replaceChildren(...rows);
  }

  private _cell(className: string, text: string): HTMLTableCellElement {
    const el = document.createElement('td');
    el.className = className;
    el.textContent = text;
    return el;
  }

  private _fenpei(fenpei: number[], model: wire.Board): void {
    for (let l = 0; l < 4; l++) {
      const id = model.player_id[l];
      const c = class_name[(id + 4 - this._viewpoint) % 4];
      this._find(`.fenpei .${c} .feng`).textContent = t().feng[l];
      this._find(`.fenpei .${c} .defen`).textContent = String(model.defen[id]);
      const diff = this._find(`.fenpei .${c} .diff`);
      diff.classList.toggle('plus', fenpei[l] > 0);
      diff.classList.toggle('minus', fenpei[l] < 0);
      diff.textContent = diff_text(fenpei[l]);
    }
  }

  private _find(selector: string): HTMLElement {
    return this._root.querySelector(selector)!;
  }
}
