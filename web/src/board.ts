// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import type { Audio } from './audio';
import { HuleDialog } from './dialog';
import { fadeOut, hide, show } from './fadein';
import type * as wire from './generated/mahjong_wasm';
import { He } from './he';
import { t } from './i18n';
import type { Pai } from './pai';
import { Shan } from './shan';
import { Shoupai } from './shoupai';
import { summary } from './summary';

const class_name = ['main', 'xiajia', 'duimian', 'shangjia'];

class Score {
  private _viewpoint: Viewpoint = 0;
  private readonly _defen: HTMLElement[] = [];

  constructor(private readonly _root: HTMLElement) {
    hide(_root);
  }

  redraw(model: wire.Board, viewpoint: Viewpoint): this {
    this._viewpoint = viewpoint;
    show(this._root);
    const text = (selector: string, value: string) => {
      this._root.querySelector(selector)!.textContent = value;
    };
    const { feng, shu, jushu } = t();
    text('.jushu', [feng[model.zhuangfeng], shu[model.jushu], jushu].filter(Boolean).join(' '));
    text('.changbang', String(model.changbang));
    text('.lizhibang', String(model.lizhibang));
    this._root.querySelector('.b100')!.setAttribute('aria-label', t().changbang);
    this._root.querySelector('.b1000')!.setAttribute('aria-label', t().lizhibang);

    for (let l = 0; l < 4; l++) {
      const id = model.player_id[l];
      const c = class_name[(id + 4 - this._viewpoint) % 4];
      this._defen[l] = this._root.querySelector(`.defen .${c}`)!;
      const span = (name: string, content: string) => {
        const el = document.createElement('span');
        el.className = name;
        el.textContent = content;
        return el;
      };
      this._defen[l].replaceChildren(span('feng', feng[l]), span('sep', ': '), String(model.defen[id]));
      this._defen[l].classList.toggle('lunban', l === model.lunban);
    }
    return this;
  }

  update(model: wire.Board): this {
    const lunban = Math.max(model.lunban, 0);
    this._defen.forEach((el, l) => el.classList.toggle('lunban', l === lunban));
    return this;
  }
}

export type Viewpoint = 0 | 1 | 2 | 3;

export class Board {
  /** 画面の手前に置く席の番号。 */
  viewpoint: Viewpoint = 0;

  private _model!: wire.Board;
  private readonly _score: Score;
  private _dialog!: HuleDialog;
  private readonly _say: (wire.UtteranceName | null)[] = [];
  private _lunban = -1;
  private _lizhi = false;
  private _timeout_id?: ReturnType<typeof setTimeout>;

  constructor(
    private readonly _root: HTMLElement,
    private readonly _pai: Pai,
    private readonly _audio: Audio = () => {},
  ) {
    this._score = new Score(this._find('.score'));
    window.addEventListener('resize', () => this._adjust());
  }

  redraw(model: wire.Board): this {
    clearTimeout(this._timeout_id);
    this._model = model;
    hide(this._find(':scope > .summary'));
    hide(this._find(':scope > .hule-dialog'));
    if (!model.shan) return this;

    this._dialog = new HuleDialog(this._find(':scope > .hule-dialog'), this._pai, this.viewpoint);
    this._score.redraw(model, this.viewpoint).update(model);
    this._shan().redraw();

    for (let l = 0; l < 4; l++) {
      const id = model.player_id[l];
      const player = this._seat('.player', l);
      player.textContent = t().dummy_name[(id + 4 - this.viewpoint) % 4];
      show(player);

      show(this._seat('.shoupai', l));
      this._shoupai(l).redraw().adjust();
      show(this._seat('.he', l));
      this._he(l).redraw();

      const say = this._seat('.say', l);
      say.textContent = '';
      hide(say);
      this._say[l] = null;
    }

    this._lunban = model.lunban;
    this._lizhi = false;
    return this;
  }

  update(model: wire.Board, msg: wire.Msg): this {
    if ('kaiju' in msg || 'qipai' in msg) return this.redraw(model);

    this._model = model;
    if (!model.shan) return this;

    if (this._lunban >= 0 && this._lunban !== model.lunban) {
      const say = this._seat('.say', this._lunban);
      if (this._say[this._lunban]) {
        fadeOut(say);
        this._say[this._lunban] = null;
      } else {
        say.textContent = '';
        hide(say);
      }
      if (this._lizhi) {
        this._score.redraw(model, this.viewpoint);
        this._lizhi = false;
      }
      this._he(this._lunban).redraw();
      this._shoupai(this._lunban).redraw();
    }

    const said = this._say[this._lunban];
    if (
      said === 'lizhi' ||
      (said === 'chi' && !('fulou' in msg)) ||
      (said === 'peng' && !('fulou' in msg)) ||
      (said === 'gang' && !('fulou' in msg || 'gang' in msg || 'kaigang' in msg))
    ) {
      fadeOut(this._seat('.say', this._lunban));
      this._say[this._lunban] = null;
    }

    if ('zimo' in msg) {
      this._shan().update();
      this._shoupai(msg.zimo.l).redraw().adjust();
    } else if ('dapai' in msg) {
      this._audio('dapai');
      this._shoupai(msg.dapai.l).dapai(msg.dapai.p);
      this._he(msg.dapai.l).dapai(msg.dapai.p);
      this._lizhi = msg.dapai.p.endsWith('*');
    } else if ('fulou' in msg) {
      this._shoupai(msg.fulou.l).redraw().adjust();
    } else if ('gang' in msg) {
      this._shoupai(msg.gang.l).redraw().adjust();
    } else if ('gangzimo' in msg) {
      this._shan().update();
      this._shoupai(msg.gangzimo.l).redraw().adjust();
    } else if ('kaigang' in msg) {
      this._shan().redraw();
    } else if ('hule' in msg) {
      this._hule(msg.hule);
    } else if ('pingju' in msg) {
      this._pingju(msg.pingju);
    } else {
      this._score.redraw(model, this.viewpoint);
    }

    this._lunban = model.lunban;
    if (this._lunban >= 0) this._score.update(model);
    return this;
  }

  summary(paipu: wire.Msg[]): void {
    const root = this._find(':scope > .summary');
    this._dialog.hide();
    summary(root, paipu, this.viewpoint);
    show(root);
    root.scrollTop = 0;
  }

  say(name: wire.UtteranceName, l: number): void {
    const el = this._seat('.say', l);
    el.textContent = t().say_text[name];
    show(el);
    this._say[l] = name;
    this._audio(`${this._model.player_id[l] as Viewpoint}/${name}`);
  }

  private _hule(hule: Extract<wire.Msg, { hule: object }>['hule']): void {
    this._fadeSay();
    this._timeout_id = setTimeout(() => {
      this._shoupai(hule.l).redraw().adjust();
      this._dialog.hule(hule, this._model);
      if (hule.damanguan) this._audio('gong');
    }, 400);
  }

  private _pingju(pingju: Extract<wire.Msg, { pingju: object }>['pingju']): void {
    this._fadeSay();
    let duration = 0;
    if (pingju.name === 'TripleRong') {
      duration = 400;
    } else if (this._lunban >= 0) {
      this._he(this._lunban).redraw();
      this._shoupai(this._lunban).redraw();
    }
    this._timeout_id = setTimeout(() => {
      for (let l = 0; l < 4; l++) this._shoupai(l).redraw();
      this._adjust();
      this._dialog.pingju(pingju, this._model);
    }, duration);
  }

  private _fadeSay(): void {
    for (let l = 0; l < 4; l++) {
      fadeOut(this._seat('.say', l));
      this._say[l] = null;
    }
  }

  private _adjust(): void {
    if (!this._model?.shan) return;
    for (let l = 0; l < 4; l++) this._shoupai(l).adjust();
  }

  private _find(selector: string): HTMLElement {
    return this._root.querySelector(selector)!;
  }

  private _seat(selector: string, l: number): HTMLElement {
    const c = class_name[(this._model.player_id[l] + 4 - this.viewpoint) % 4];
    return this._find(`:scope > ${selector}.${c}`);
  }

  private _shan(): Shan {
    return new Shan(this._find('.score .shan'), this._pai, this._model.shan!);
  }

  private _shoupai(l: number): Shoupai {
    return new Shoupai(this._seat('.shoupai', l), this._pai, this._model.shoupai[l]);
  }

  private _he(l: number): He {
    return new He(this._seat('.he', l), this._pai, this._model.he[l]);
  }
}
