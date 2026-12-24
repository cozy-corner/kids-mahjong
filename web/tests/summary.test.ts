import { beforeEach, describe, expect, it } from 'vitest';
import html from '../index.html?raw';
import type * as wire from '../src/generated/mahjong_wasm';
import { setLang, t } from '../src/i18n';
import { summary } from '../src/summary';
import { mount } from './fixtures/boards';

beforeEach(() => {
  setLang('ja');
  mount(html);
});

const texts = (selector: string) =>
  [...document.querySelectorAll(selector)].map((e) => e.textContent);
const classes = (selector: string) =>
  [...document.querySelectorAll(selector)].map((e) => e.className);

const qipai = (jushu: number, changbang: number) =>
  ({ qipai: { zhuangfeng: 0, jushu, changbang } }) as unknown as wire.Msg;

const log = [
  { kaiju: { id: 0, qijia: 0 } },
  qipai(0, 0),
  { dapai: { l: 2, p: 'm1*' } },
  { dapai: { l: 3, p: 'm2' } },
  { hule: { l: 1, baojia: 3, fenpei: [0, 9000, 0, -8000] } },
  qipai(1, 1),
  { pingju: { name: 'Exhaustive', fenpei: [3000, -1000, -1000, -1000] } },
  { jieju: { defen: [-100, 34100, 24000, 17000], rank: [4, 1, 2, 3], point: ['-50', '44', '4', '-13'] } },
] as unknown as wire.Msg[];

describe('summary', () => {
  it('lists each hand from the own seat', () => {
    summary(document.querySelector('.summary')!, log, 0);
    expect(texts('.r_player .player')).toEqual(t().dummy_name);
    expect(texts('.r_diff .jushu')).toEqual(['とん 1 きょく', 'とん 2 きょく']);
    expect(texts('.r_diff .changbang')).toEqual(['0 ほんば', '1 ほんば']);
    expect(texts('.r_diff .last')).toEqual([t().say_text.rong, t().summary.pingju]);
    // 1局は席の番号が門風。2局は席1が親なので、席0は北家
    expect(texts('.r_diff .diff')).toEqual(['', '+9,000', '', '-8,000', '-1,000', '+3,000', '-1,000', '-1,000']);
    expect(classes('.r_diff .diff').slice(0, 4)).toEqual(['diff', 'diff hule', 'diff', 'diff baojia']);
    expect(texts('.r_diff .lizhi')).toEqual(['', '', '*', '', '', '', '', '']);
    expect(classes('.r_diff .back').slice(4)).toEqual(['back', 'back zhuangjia', 'back', 'back']);
  });

  it('ends with the scores and the ranking points', () => {
    summary(document.querySelector('.summary')!, log, 0);
    expect(texts('.r_defen .defen')).toEqual(['-100', '34,100', '24,000', '17,000']);
    expect(classes('.r_defen .defen')).toEqual(['defen minus', 'defen plus', 'defen', 'defen']);
    expect(texts('.r_point .point')).toEqual(['-50', '+44', '+4', '-13']);
  });

  it('replaces the rows of the last game', () => {
    const root = document.querySelector<HTMLElement>('.summary')!;
    summary(root, log, 0);
    summary(root, log, 0);
    expect(texts('.r_diff .jushu')).toHaveLength(2);
  });
});
