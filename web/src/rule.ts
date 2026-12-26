// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import preset from './conf/rule.json';
import type * as wire from './generated/mahjong_wasm';
import { rule_en } from './i18n/rule_en';
import { saved_rule } from './saved_rule';

const STORAGE = 'Majiang.rule';

export function rule(param: wire.Rule = {}): Required<wire.Rule> {
  return {
    配給原点: 25000,
    順位点: ['20.0', '10.0', '-10.0', '-20.0'],
    連風牌は2符: false,
    赤牌: { m: 1, p: 1, s: 1 },
    クイタンあり: true,
    喰い替え許可レベル: 0,
    場数: 2,
    途中流局あり: true,
    流し満貫あり: true,
    ノーテン宣言あり: false,
    ノーテン罰あり: true,
    最大同時和了数: 2,
    連荘方式: 2,
    トビ終了あり: true,
    オーラス止めあり: true,
    延長戦方式: 1,
    一発あり: true,
    裏ドラあり: true,
    カンドラあり: true,
    カン裏あり: true,
    カンドラ後乗せ: true,
    ツモ番なしリーチあり: false,
    リーチ後暗槓許可レベル: 2,
    役満の複合あり: true,
    ダブル役満あり: true,
    数え役満あり: true,
    役満パオあり: true,
    切り上げ満貫あり: false,
    ...param,
  };
}

const inputs = (form: HTMLFormElement, name: string) => [...form.querySelectorAll<HTMLInputElement>(`input[name="${name}"]`)];
const input = (form: HTMLFormElement, name: string) => inputs(form, name)[0];
const checked = (form: HTMLFormElement, name: string) => inputs(form, name).find((el) => el.checked);

function select_radio(form: HTMLFormElement, name: string, value: unknown): boolean {
  const el = inputs(form, name).find((el) => el.value === String(Number(value)));
  if (el) el.checked = true;
  return el !== undefined;
}

export function set_form(form: HTMLFormElement, value: Required<wire.Rule>): void {
  const defaults = rule();
  for (const key of Object.keys(defaults) as (keyof wire.Rule)[]) {
    if (key === '順位点') {
      const points = Array.isArray(value.順位点) && value.順位点.length === 4 ? value.順位点.map(String) : defaults.順位点;
      input(form, '順位点四捨五入あり').checked = !points.some((p) => p.includes('.'));
      inputs(form, key).forEach((el, i) => (el.value = points[i]));
    } else if (key === '赤牌') {
      const { m, p, s } = value.赤牌 ?? defaults.赤牌;
      [m, p, s].forEach((n, i) => {
        inputs(form, key)[i].value = String(n);
        repair_hongpai(inputs(form, key)[i]);
      });
    } else if (key === '配給原点') {
      input(form, key).value = String(value.配給原点);
      repair_defen(input(form, key));
    } else if (input(form, key).type === 'checkbox') {
      input(form, key).checked = Boolean(value[key]);
    } else if (!select_radio(form, key, value[key])) {
      select_radio(form, key, defaults[key]);
    }
  }
  repair_point(form);
  repair_gang(form);
  repair_damanguan(form);
}

export function get_form(form: HTMLFormElement): wire.Rule {
  const value: Record<string, unknown> = {};
  for (const key of Object.keys(rule())) {
    if (key === '順位点') {
      value[key] = inputs(form, key).map((el) => el.value);
    } else if (key === '赤牌') {
      const [m, p, s] = inputs(form, key).map((el) => Number(el.value));
      value[key] = { m, p, s };
    } else if (input(form, key).type === 'radio') {
      const n = Number(checked(form, key)!.value);
      value[key] = inputs(form, key).length === 2 ? n !== 0 : n;
    } else if (input(form, key).type === 'checkbox') {
      value[key] = input(form, key).checked;
    } else {
      value[key] = Number(input(form, key).value);
    }
  }
  return value as wire.Rule;
}

export function round_point(p: number | string, round: boolean): string {
  let n = Number(p);
  if (!Number.isFinite(n)) n = 0;
  const text = round ? String(Math.trunc(n)) : n.toFixed(1);
  if (Number(text) > 0) return `+${text}`;
  return Number(text) === 0 ? text.replace('-', '') : text;
}

export function repair_point(form: HTMLFormElement): void {
  const round = input(form, '順位点四捨五入あり').checked;
  const [first, ...rest] = inputs(form, '順位点');
  let sum = 0;
  for (const el of rest) {
    // 対局が受け付けるのは、1着（他の和）が絶対値3000までになる範囲
    el.value = round_point(Math.abs(Number(el.value)) <= 1000 ? el.value : 0, round);
    sum += Number(el.value);
  }
  first.value = round_point(-sum, round);
}

export function repair_gang(form: HTMLFormElement): void {
  const on = (name: string) => checked(form, name)?.value === '1';
  const enable = (name: string, enabled: boolean) => {
    for (const el of inputs(form, name)) el.disabled = !enabled;
  };

  const ura = on('裏ドラあり') && on('カンドラあり');
  enable('カン裏あり', ura);
  if (!ura) select_radio(form, 'カン裏あり', 0);

  enable('カンドラ後乗せ', on('カンドラあり'));
  if (!on('カンドラあり')) input(form, 'カンドラ後乗せ').checked = false;
}

export function repair_damanguan(form: HTMLFormElement): void {
  const compound = checked(form, '役満の複合あり')?.value === '1';
  for (const el of inputs(form, 'ダブル役満あり')) el.disabled = !compound;
  if (!compound) select_radio(form, 'ダブル役満あり', 0);
}

function repair_defen(el: HTMLInputElement): void {
  if (!/^[1-9]\d{0,4}$/.test(el.value)) el.value = String(rule().配給原点);
}

function repair_hongpai(el: HTMLInputElement): void {
  if (!/^[0-4]$/.test(el.value)) el.value = '0';
}

let listeners: AbortController | undefined;

export function setup(root: HTMLElement): void {
  listeners?.abort();
  listeners = new AbortController();
  const { signal } = listeners;

  const en = document.documentElement.lang === 'en';
  const label = (ja: string) => (en ? rule_en[ja] : ja);
  for (const el of document.querySelectorAll<HTMLElement>('[data-i18n]')) el.textContent = label(el.dataset.i18n!);
  if (en) document.title = rule_en['ルール設定'];

  const find = <T extends HTMLElement>(selector: string) => root.querySelector<T>(selector)!;
  const form = find<HTMLFormElement>('form');
  const select = find<HTMLSelectElement>('select[name="プリセット"]');
  const message = find('.message');
  let unsaved = false;

  const add_custom = () => {
    if (!select.querySelector('option[value="-"]')) {
      const option = document.createElement('option');
      option.value = '-';
      option.textContent = label('カスタムルール');
      select.append(option);
    }
    select.value = '-';
  };

  const saved = saved_rule();
  if (saved) add_custom();
  set_form(form, rule(saved));

  const on = (name: string, repair: (el: HTMLInputElement) => void) => {
    for (const el of inputs(form, name)) el.addEventListener('change', () => repair(el), { signal });
  };
  on('配給原点', repair_defen);
  on('順位点', () => repair_point(form));
  on('順位点四捨五入あり', () => repair_point(form));
  on('赤牌', repair_hongpai);
  on('裏ドラあり', () => repair_gang(form));
  on('カンドラあり', () => repair_gang(form));
  on('役満の複合あり', () => repair_damanguan(form));

  form.addEventListener('change', (ev) => (unsaved ||= ev.target !== select), { signal });

  find('button[name="プリセット"]').addEventListener(
    'click',
    () => {
      const key = select.value;
      set_form(form, rule(key === '-' ? saved_rule() : (preset as Record<string, unknown>)[key] as wire.Rule));
      unsaved = true;
    },
    { signal },
  );

  let timer: ReturnType<typeof setTimeout> | undefined;
  form.addEventListener(
    'submit',
    (ev) => {
      ev.preventDefault();
      set_form(form, rule(get_form(form)));
      try {
        localStorage.setItem(STORAGE, JSON.stringify(get_form(form)));
      } catch {
        return;
      }
      unsaved = false;
      add_custom();
      message.classList.remove('hide');
      message.scrollIntoView?.({ block: 'nearest' });
      clearTimeout(timer);
      timer = setTimeout(() => message.classList.add('hide'), 2000);
    },
    { signal },
  );
  message.addEventListener('click', () => message.classList.add('hide'), { signal });

  window.addEventListener(
    'beforeunload',
    (ev) => {
      if (unsaved) ev.preventDefault();
    },
    { signal },
  );
}
