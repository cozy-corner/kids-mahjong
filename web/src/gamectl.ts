// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { t } from './i18n';
import { modified } from './selector';

const clamp = (speed: number) => Math.min(Math.max(Math.trunc(speed), 1), 5);

export class GameCtl {
  private _speed = 3;

  constructor(
    private readonly _root: HTMLElement,
    private readonly _storage: string,
  ) {
    try {
      this._speed = clamp(Number(JSON.parse(localStorage.getItem(_storage) ?? '{}').speed) || 3);
    } catch {
      // 保存できない環境では初期値で遊ぶ
    }
    this._find('.minus').onclick = () => (this.speed = this._speed - 1);
    this._find('.plus').onclick = () => (this.speed = this._speed + 1);
    window.addEventListener('keydown', (ev) => {
      if (ev.key === 'Enter' && ev.repeat) ev.preventDefault();
    });
    window.addEventListener('keydown', (ev) => {
      if (modified(ev) || ev.repeat || this._root.closest('.hide')) return;
      if (ev.key === '-') this.speed = this._speed - 1;
      else if (ev.key === '+') this.speed = this._speed + 1;
    });
    this.redraw();
  }

  get speed(): number {
    return this._speed;
  }

  set speed(speed: number) {
    this._speed = clamp(speed);
    this._dots();
    try {
      localStorage.setItem(this._storage, JSON.stringify({ speed: this._speed }));
    } catch {
      // 保存できなくても、この回の速さは変わる
    }
  }

  redraw(): this {
    this._find('.speed').setAttribute('aria-label', t().speed);
    this._dots();
    return this;
  }

  private _dots(): void {
    this._root.querySelectorAll('.speed span').forEach((el, i) => el.classList.toggle('off', i >= this._speed));
  }

  private _find(selector: string): HTMLElement {
    return this._root.querySelector(selector)!;
  }
}
