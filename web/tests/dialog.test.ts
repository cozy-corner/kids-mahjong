import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import html from '../index.html?raw';
import { Board } from '../src/board';
import { HuleDialog } from '../src/dialog';
import { run } from '../src/game';
import type * as wire from '../src/generated/mahjong_wasm';
import { setLang, t } from '../src/i18n';
import { loadPai, type Pai } from '../src/pai';
import { Player } from '../src/player';
import { board, hidden, mount, open } from './fixtures/boards';

type Hule = Extract<wire.Msg, { hule: object }>['hule'];

let pai: Pai;
let root: HTMLElement;

beforeEach(async () => {
  vi.stubGlobal('fetch', async () => new Response('', { status: 404 }));
  setLang('ja');
  pai = await loadPai();
  root = mount(html);
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const $ = (selector: string) => document.querySelector<HTMLElement>(selector)!;
const text = (selector: string) => $(selector).textContent;
// #board は対局の外では隠れているので、盤の中だけを見る
const shown = (selector: string) => !$(selector).closest('.board .hide');

function hule(change: Partial<Hule> = {}): Hule {
  return {
    l: 1,
    shoupai: open(['m4', 'm5', 'm6'], 'm7'),
    baojia: 0,
    fubaopai: null,
    fu: 30,
    fanshu: 4,
    defen: 8000,
    hupai: [
      { name: 'Lizhi', fanshu: 1 },
      { name: 'Pinghu', fanshu: 1 },
    ],
    fenpei: [-8000, 9000, 0, 0],
    hudi: [],
    ...change,
  };
}

const dialog = () => new HuleDialog($('.hule-dialog'), pai);

const rows: Hule['hudi'] = [
  { item: 'Fudi', fu: 20, tiles: [] },
  { item: 'MenqianRong', fu: 10, tiles: [] },
  { item: 'Ankezi', fu: 8, tiles: ['z7', 'z7', 'z7'], yaojiu: true },
  { item: 'Jiangpai', fu: 2, tiles: ['z6', 'z6'] },
  { item: 'Kanzhang', fu: 2, tiles: ['m4', 'm0', 'm6'], hulepai: 1 },
];
const total = () => [...document.querySelectorAll('.hudi .total')].map((r) => [...r.children].map((e) => e.textContent));
const cells = (c: string) => [...document.querySelectorAll(`.hudi tr:not(.total) ${c}`)].map((e) => e.textContent);

describe('HuleDialog', () => {
  it('shows the tiles behind each part of the fu', () => {
    dialog().hule(hule({ fu: 50, hudi: rows, hudi_total: 42 }), board());
    expect(cells('.name')).toEqual(['きほん', 'なかずに ろん', '1・9・じはい あんこ', 'やくはい あたま', 'かんちゃん']);
    expect(cells('.fu')).toEqual(['20', '10', '8', '2', '2']);
    expect(document.querySelectorAll('.hudi .pai')).toHaveLength(8);
    expect($('.hudi .hulepai').dataset.pai).toBe('m0');
    expect(total()).toEqual([['', 'あわせて', '42', ''], ['', '→', '50', 'ふ']]);
  });

  it('calls a set of four a kan', () => {
    const hudi: Hule['hudi'] = [
      { item: 'Ankezi', fu: 32, tiles: ['z7', 'z7', 'z7', 'z7'], yaojiu: true },
      { item: 'FulouKezi', fu: 8, tiles: ['p2', 'p2', 'p2', 'p2'] },
      { item: 'FulouKezi', fu: 2, tiles: ['s2', 's2', 's2'] },
      { item: 'RongKezi', fu: 4, tiles: ['z6', 'z6', 'z6'], hulepai: 2, yaojiu: true },
    ];
    dialog().hule(hule({ fu: 50, hudi_total: 50, hudi }), board());
    expect(cells('.name')).toEqual(['1・9・じはい あんかん', '2から8 みんかん', '2から8 みんこ', '1・9・じはい みんこ']);
  });

  it('draws a called set and a concealed kan as in the hand', () => {
    const hudi: Hule['hudi'] = [
      { item: 'FulouKezi', fu: 2, tiles: ['p2', 'p2', 'p2'], fulou: 'p222=' },
      { item: 'Ankezi', fu: 32, tiles: ['z7', 'z7', 'z7', 'z7'], fulou: 'z7777', yaojiu: true },
    ];
    dialog().hule(hule({ fu: 60, hudi_total: 54, hudi }), board());
    expect(document.querySelectorAll('.hudi .rotate')).toHaveLength(1);
    const backs = [...document.querySelectorAll<HTMLElement>('.hudi .pai')].map((e) => e.dataset.pai);
    expect(backs).toEqual(['p2', 'p2', 'p2', '_', 'z7', 'z7', '_']);
    expect(cells('.name')).toEqual(['2から8 みんこ', '1・9・じはい あんかん']);
  });

  it('raises an open ron without fu to thirty without a row for it', () => {
    const hudi: Hule['hudi'] = [{ item: 'Fudi', fu: 20, tiles: [] }];
    dialog().hule(hule({ fu: 30, hudi_total: 20, hudi }), board());
    expect(total()).toEqual([['', 'あわせて', '20', ''], ['', '→', '30', 'ふ']]);
  });

  it('drops the arrow when nothing is rounded', () => {
    const hudi: Hule['hudi'] = [{ item: 'Fudi', fu: 20, tiles: [] }];
    dialog().hule(hule({ fu: 20, hudi_total: 20, hudi }), board());
    expect(total()).toEqual([['', 'あわせて', '20', 'ふ']]);
  });

  it('names the two winds of a double wind pair', () => {
    const hudi: Hule['hudi'] = [
      { item: 'Zhuangfeng', fu: 2, tiles: ['z1', 'z1'] },
      { item: 'Menfeng', fu: 2, tiles: ['z1', 'z1'] },
    ];
    dialog().hule(hule({ fu: 30, hudi_total: 24, hudi }), board());
    expect(cells('.name')).toEqual(['ばかぜ あたま', 'じかぜ あたま']);
  });

  it('shows seven pairs as a single row', () => {
    const hudi: Hule['hudi'] = [{ item: 'Qiduizi', fu: 25, tiles: [] }];
    dialog().hule(hule({ fu: 25, hudi_total: 25, hudi }), board());
    expect(cells('.name')).toEqual(['ちーといつ']);
    expect(document.querySelector('.hudi .total')).toBeNull();
  });

  it('replaces the rows of the last win, and clears them for a yakuman', () => {
    const view = dialog();
    view.hule(hule({ fu: 50, hudi: rows, hudi_total: 42 }), board());
    view.hule(hule({ fu: 20, hudi: [rows[0]], hudi_total: 20 }), board());
    expect(cells('.fu')).toEqual(['20']);
    view.hule(hule({ damanguan: 1, fu: undefined, fanshu: undefined }), board());
    expect($('.hudi').textContent).toBe('');
  });

  it.each([
    [0, 12000, 'manguan'],
    [1, 8000, 'manguan'],
    [1, 12000, 'haneman'],
    [1, 16000, 'baiman'],
    [1, 24000, 'sanbaiman'],
  ] as const)('names the hand of seat %i worth %i', (l, defen, name) => {
    dialog().hule(hule({ l, defen }), board());
    expect(text('.hupai .defen')).toBe(`30 ふ 4 はん ${t()[name]} ${defen} てん`);
  });

  it.each([
    [32000, 1, 0],
    [64000, 2, 1],
  ])('names a %i hand by its yakuman count', (defen, damanguan, i) => {
    const hupai: Hule['hupai'] = [{ name: 'Dasanyuan', damanguan }];
    dialog().hule(hule({ defen, hupai, damanguan, fu: undefined, fanshu: undefined }), board());
    expect(text('.hupai .defen')).toBe(`${t().damanguan[i]} ${defen} てん`);
    expect(text('.hupai .fanshu')).toBe('*'.repeat(damanguan));
  });

  it('shows the hand, every yaku, the sticks and what each seat gains', () => {
    dialog().hule(hule(), board({ changbang: 2 }));
    expect(shown('.hule-dialog .hule')).toBe(true);
    expect(shown('.hule-dialog .pingju')).toBe(false);
    expect($('.hule .bingpai').querySelectorAll('.pai')).toHaveLength(4);
    const names = [...document.querySelectorAll('.hupai .name')].map((e) => e.textContent);
    expect(names).toEqual([t().hupai.Lizhi, t().hupai.Pinghu]);
    expect(text('.hule .jicun .changbang')).toBe('2');
    expect(document.querySelector('.hule .jicun .chouma.b100')!.getAttribute('aria-label')).toBe('ほんば');
    expect(shown('.hule .shan .fubaopai')).toBe(false);
    expect(text('.fenpei .main .feng')).toBe('とん');
    expect(text('.fenpei .main .defen')).toBe('25000');
    expect(text('.fenpei .main .diff')).toBe('-8000');
    expect($('.fenpei .main .diff').classList.contains('minus')).toBe(true);
    expect(text('.fenpei .xiajia .diff')).toBe('+9000');
    expect(text('.fenpei .duimian .diff')).toBe('');
  });

  it('shows the hidden dora of a riichi win', () => {
    dialog().hule(hule({ fubaopai: ['p1'] }), board({ shan: { paishu: 0, baopai: ['m1'], fubaopai: ['p1'] } }));
    expect(shown('.hule .shan .fubaopai')).toBe(true);
  });

  it('shows the kind of a draw', () => {
    const view = dialog();
    view.pingju({ name: 'Exhaustive', shoupai: [null, null, null, null], fenpei: [1500, -1500, 0, 0] }, board());
    expect(text('.hule-dialog .pingju')).toBe(t().pingju.Exhaustive);
    expect(shown('.hule-dialog .hule')).toBe(false);
    expect(text('.fenpei .main .diff')).toBe('+1500');
    view.hide();
    expect(shown('.hule-dialog .pingju')).toBe(false);
  });
});

describe('Board', () => {
  it('scrolls a result back to the top only once it is on the screen', () => {
    vi.useFakeTimers();
    const view = new Board(root, pai);
    view.redraw(board({ lunban: 1 }));
    const resetWhileShown = (selector: string) => {
      const el = $(selector);
      const seen: boolean[] = [];
      Object.defineProperty(el, 'scrollTop', { set: () => seen.push(!el.classList.contains('hide')), configurable: true });
      return seen;
    };
    const dialogResets = resetWhileShown('.hule-dialog');
    const summaryResets = resetWhileShown('.summary');
    const model = board({ lunban: 1, shoupai: [board().shoupai[0], hidden(13), hidden(13), hidden(13)] });
    view.update(model, { hule: hule() });
    vi.advanceTimersByTime(400);
    expect(dialogResets.at(-1)).toBe(true);
    view.summary([]);
    expect(summaryResets.at(-1)).toBe(true);
  });

  it('moves through two wins on one discard with a tap on the dialog for each', async () => {
    vi.useFakeTimers();
    const view = new Board(root, pai);
    view.redraw(board({ lunban: 1 }));
    const model = board({ lunban: 1, shoupai: [board().shoupai[0], hidden(13), hidden(13), hidden(13)] });
    const step = (msg: wire.Msg | null, finished = false): wire.StepOutput => ({
      events: msg ? [{ msg, board: model }] : [],
      utterances: [],
      replies: finished ? [] : [{}],
      finished,
    });
    const queue = [step({ hule: hule() }), step({ hule: hule({ l: 2, hupai: [{ name: 'Yifa', fanshu: 1 }] }) }), step(null, true)];
    const game = { step: vi.fn(() => queue.shift()!) };
    const done = run(game, view, new Player(root, pai), { speed: 3 });

    await vi.advanceTimersByTimeAsync(2000);
    expect(text('.hupai .name')).toBe(t().hupai.Lizhi);
    expect(game.step).toHaveBeenCalledTimes(1);
    $('.hule-dialog .fenpei').click();
    await vi.advanceTimersByTimeAsync(2000);
    expect(text('.hupai .name')).toBe(t().hupai.Yifa);
    expect(game.step).toHaveBeenCalledTimes(2);
    $('.hule-dialog .fenpei').click();
    await vi.advanceTimersByTimeAsync(2000);
    await done;
  });

  it('drops the last result when a new game starts', () => {
    vi.useFakeTimers();
    const view = new Board(root, pai);
    view.redraw(board({ lunban: 1 }));
    view.summary([]);
    view.update(board({ lunban: 1, shoupai: [board().shoupai[0], hidden(13), hidden(13), hidden(13)] }), { hule: hule() });
    view.update(board({ shan: null }), { kaiju: { id: 0, qijia: 0 } });
    vi.advanceTimersByTime(400);
    expect(shown('.summary')).toBe(false);
    expect(shown('.hule-dialog')).toBe(false);
  });

  it('shows the dialog 400ms after each win and hides it at the next deal', () => {
    vi.useFakeTimers();
    const view = new Board(root, pai);
    view.redraw(board({ lunban: 1 }));
    const model = board({ lunban: 1, shoupai: [board().shoupai[0], hidden(13), hidden(13), hidden(13)] });
    view.update(model, { hule: hule() });
    vi.advanceTimersByTime(399);
    expect(shown('.hule-dialog')).toBe(false);
    vi.advanceTimersByTime(1);
    expect(shown('.hule-dialog')).toBe(true);
    view.update(model, { hule: hule({ l: 2, hupai: [{ name: 'Yifa', fanshu: 1 }] }) });
    vi.advanceTimersByTime(400);
    expect(text('.hupai .name')).toBe(t().hupai.Yifa);
    view.redraw(board());
    expect(shown('.hule-dialog')).toBe(false);
  });
});
