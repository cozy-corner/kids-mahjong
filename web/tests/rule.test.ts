import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import html from '../rule.html?raw';
import preset from '../src/conf/rule.json';
import { rule_en } from '../src/i18n/rule_en';
import { get_form, setup } from '../src/rule';

const $ = <T extends HTMLElement = HTMLInputElement>(selector: string) => document.querySelector<T>(selector)!;
const inputs = (name: string) => [...document.querySelectorAll<HTMLInputElement>(`input[name="${name}"]`)];
const form = () => $<HTMLFormElement>('form');
const submit = () => $<HTMLButtonElement>('button[type="submit"]').click();
const saved = () => JSON.parse(localStorage.getItem('Majiang.rule')!);

function change(el: HTMLInputElement, value: string) {
  el.value = value;
  el.dispatchEvent(new Event('change', { bubbles: true }));
}

function check(name: string, value: string) {
  const el = inputs(name).find((input) => input.value === value)!;
  el.checked = true;
  el.dispatchEvent(new Event('change', { bubbles: true }));
}

function load(name: string) {
  $<HTMLSelectElement>('select').value = name;
  $<HTMLButtonElement>('button[name="プリセット"]').click();
}

function open() {
  document.body.innerHTML = /<body[^>]*>([\s\S]*)<\/body>/.exec(html)![1];
  setup(document.body);
}

const leaving = () => {
  const event = new Event('beforeunload', { cancelable: true });
  window.dispatchEvent(event);
  return event.defaultPrevented;
};

const DEFAULT = {
  配給原点: 25000,
  順位点: ['+20.0', '+10.0', '-10.0', '-20.0'],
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
};

beforeEach(() => {
  localStorage.clear();
  document.documentElement.lang = 'ja';
});

afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe('rule settings', () => {
  it('shows the default rule', () => {
    open();
    expect(get_form(form())).toEqual(DEFAULT);
  });

  it('asks for no keypad that lacks a minus sign for the rank points', () => {
    open();
    expect(inputs('順位点').map((el) => el.getAttribute('inputmode'))).toEqual([null, null, null, null]);
  });

  it.each([
    ['select[name="プリセット"]', 'プリセット'],
    ['input[name="配給原点"]', '配給原点'],
  ])('names %s by its heading', (selector, heading) => {
    open();
    expect([...$<HTMLInputElement>(selector).labels!].map((label) => label.textContent)).toEqual([heading]);
  });

  it.each(['Mリーグルール', 'Classicルール'] as const)('saves every item of %s as Majiang does', (name) => {
    open();
    load(name);
    submit();
    expect(saved()).toEqual(preset[name]);
  });

  it('lays a partly saved rule over the defaults', () => {
    localStorage.setItem('Majiang.rule', '{"場数":1}');
    open();
    expect(get_form(form())).toEqual({ ...DEFAULT, 場数: 1 });
  });

  it('shows the default rule when the saved one is broken', () => {
    localStorage.setItem('Majiang.rule', '{');
    open();
    expect(get_form(form())).toEqual(DEFAULT);
  });

  it('replaces saved values that no match accepts', () => {
    localStorage.setItem('Majiang.rule', '{"場数":3,"順位点":5,"赤牌":{"m":9},"配給原点":-1}');
    open();
    expect(get_form(form())).toEqual({ ...DEFAULT, 赤牌: { m: 0, p: 0, s: 0 } });
  });

  it('shows the default rule when localStorage throws', () => {
    const fail = () => {
      throw new Error('denied');
    };
    vi.stubGlobal('localStorage', { getItem: fail, setItem: fail, clear: () => {} });
    open();
    expect(get_form(form())).toEqual(DEFAULT);
    check('場数', '1');
    submit();
    expect($('.message').classList.contains('hide')).toBe(true);
    expect(leaving()).toBe(true);
  });

  it('rounds the rank points to one decimal', () => {
    open();
    const points = inputs('順位点');
    change(points[1], '12.25');
    change(points[2], 'abc');
    change(points[3], '1000.1');
    expect(points[1].value).toMatch(/^\+12\.\d$/);
    expect([points[2].value, points[3].value]).toEqual(['0.0', '0.0']);
    change(points[1], '0.1');
    change(points[2], '0.2');
    change(points[3], '-0.4');
    expect(points[0].value).toBe('+0.1');
  });

  it('drops the decimals when rounding is checked', () => {
    open();
    change(inputs('順位点')[1], '12.5');
    $('input[name="順位点四捨五入あり"]').click();
    expect(inputs('順位点').map((el) => el.value)).toEqual(['+18', '+12', '-10', '-20']);
  });

  it.each(['', '0', '-1', '12.5', 'abc', '100000'])('restores the starting points from "%s"', (value) => {
    open();
    change($('input[name="配給原点"]'), value);
    expect($('input[name="配給原点"]').value).toBe('25000');
  });

  it.each(['5', '-1', 'abc'])('resets a red tile count of "%s"', (value) => {
    open();
    change(inputs('赤牌')[0], value);
    expect(inputs('赤牌')[0].value).toBe('0');
  });

  it('disables what depends on another item', () => {
    open();
    check('裏ドラあり', '0');
    expect(inputs('カン裏あり').every((el) => el.disabled)).toBe(true);
    check('カンドラあり', '0');
    const later = $('input[name="カンドラ後乗せ"]');
    expect([later.disabled, later.checked]).toEqual([true, false]);
    check('役満の複合あり', '0');
    expect(inputs('ダブル役満あり').every((el) => el.disabled)).toBe(true);
    expect(get_form(form())).toMatchObject({ カン裏あり: false, カンドラ後乗せ: false, ダブル役満あり: false });
  });

  it('offers the custom rule only when one is saved', () => {
    open();
    expect(document.querySelector('option[value="-"]')).toBeNull();
    check('場数', '1');
    submit();
    expect($<HTMLSelectElement>('select').value).toBe('-');
    open();
    expect($<HTMLSelectElement>('select').value).toBe('-');
    expect(get_form(form()).場数).toBe(1);
  });

  it('asks before leaving with unsaved changes', () => {
    open();
    expect(leaving()).toBe(false);
    check('場数', '1');
    expect(leaving()).toBe(true);
    submit();
    expect(leaving()).toBe(false);
  });

  it('hides the saved message after 2 seconds', () => {
    vi.useFakeTimers();
    open();
    submit();
    expect($('.message').classList.contains('hide')).toBe(false);
    vi.advanceTimersByTime(2000);
    expect($('.message').classList.contains('hide')).toBe(true);
  });

  it('repairs what was typed without a change event when saving', () => {
    open();
    $('input[name="配給原点"]').value = '';
    inputs('順位点')[1].value = '12.25';
    inputs('赤牌')[0].value = '9';
    submit();
    expect(saved().配給原点).toBe(25000);
    expect(saved().順位点[1]).toMatch(/^\+12\.\d$/);
    expect(saved().赤牌.m).toBe(0);
  });

  it('never shows a negative zero', () => {
    open();
    const points = inputs('順位点');
    change(points[1], '0.1');
    change(points[2], '0.2');
    change(points[3], '-0.3');
    expect(points[0].value).toBe('0.0');
    change(points[1], '-0.04');
    expect(points[1].value).toBe('0.0');
  });

  it('has English for every label', () => {
    const labels = [...html.matchAll(/data-i18n="([^"]+)"/g)].map((match) => match[1]);
    expect(labels.length).toBeGreaterThan(50);
    for (const label of [...labels, 'カスタムルール']) expect(rule_en[label], label).toBeTruthy();
  });

  it('shows English when English is chosen', () => {
    document.documentElement.lang = 'en';
    open();
    expect($('h1').textContent).toBe(rule_en['ルール設定']);
  });
});
