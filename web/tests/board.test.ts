import { afterEach, beforeEach, describe, expect, expectTypeOf, it, vi } from 'vitest';
import html from '../index.html?raw';
import type { AudioName } from '../src/audio';
import { Board } from '../src/board';
import type * as wire from '../src/generated/mahjong_wasm';
import { He } from '../src/he';
import { setLang, t } from '../src/i18n';
import { mianzi } from '../src/mianzi';
import { loadPai, type Pai } from '../src/pai';
import { scale } from '../src/scale';
import { board, hidden, open, undealt } from './fixtures/boards';

let pai: Pai;
let root: HTMLElement;

beforeEach(async () => {
  vi.stubGlobal('fetch', async () => new Response('', { status: 404 }));
  setLang('ja');
  pai = await loadPai();
  document.body.innerHTML = /<body>([\s\S]*)<\/body>/.exec(html)![1];
  root = $('#board > .board');
});

afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

function $(selector: string): HTMLElement {
  const el = document.querySelector<HTMLElement>(selector);
  if (!el) throw new Error(`no element: ${selector}`);
  return el;
}

function tiles(el: Element): string[] {
  return [...el.querySelectorAll<HTMLElement>('.pai')].map((e) => e.dataset.pai!);
}

function rotated(el: Element): string[] {
  return tiles(el.querySelector('.rotate')!);
}

describe('mianzi', () => {
  it.each([
    ['m1-23', ['m1', 'm2', 'm3'], ['m1']],
    ['m34-0', ['m4', 'm3', 'm0'], ['m4']],
    ['p555+', ['p5', 'p5', 'p5'], ['p5']],
    ['p555=', ['p5', 'p5', 'p5'], ['p5']],
    ['p555-', ['p5', 'p5', 'p5'], ['p5']],
    ['p550+', ['p5', 'p5', 'p0'], ['p0']],
    ['p550=', ['p5', 'p0', 'p5'], ['p0']],
    ['p550-', ['p0', 'p5', 'p5'], ['p0']],
    ['s555=0', ['s5', 's5', 's0', 's5'], ['s5', 's0']],
    ['z1111-', ['z1', 'z1', 'z1', 'z1'], ['z1']],
    ['m5505', ['_', 'm0', 'm5', '_'], null],
  ] as const)('lines up %s', (m, order, turned) => {
    const el = mianzi(pai)(m);
    expect(tiles(el)).toEqual(order);
    if (turned) expect(rotated(el)).toEqual(turned);
    else expect(el.querySelector('.rotate')).toBeNull();
  });
});

describe('Board', () => {
  it('shows the own hand with the drawn tile apart, and the others face down', () => {
    new Board(root, pai).redraw(board());
    const own = $('.shoupai.main .bingpai');
    expect(tiles(own)).toEqual(['m1', 'm2', 'm3', 'p0', 'p5', 's7', 's8', 's9', 'z1', 'z1', 'z5', 'z6', 'z7', 'm9']);
    expect(tiles(own.querySelector('.zimo')!)).toEqual(['m9']);
    for (const c of ['xiajia', 'duimian', 'shangjia']) {
      expect(tiles($(`.shoupai.${c} .bingpai`))).toEqual(Array(13).fill('_'));
    }
  });

  it('puts the own seat in front when it is not the first dealer', () => {
    const view = new Board(root, pai);
    view.viewpoint = 2;
    // 席1が親。門風 l の席の番号は (1 + l) % 4
    view.redraw(
      board({
        player_id: [1, 2, 3, 0],
        defen: [100, 200, 300, 400],
        shoupai: [hidden(13), open(['m1']), hidden(13), hidden(13)],
      }),
    );
    expect(tiles($('.shoupai.main .bingpai'))).toEqual(['m1']);
    expect($('.defen .main').textContent).toBe('なん: 300');
    expect($('.defen .shangjia').textContent).toBe('とん: 200');
    expect($('.player.main').textContent).toBe(t().dummy_name[0]);
    expect($('.player.xiajia').textContent).toBe(t().dummy_name[1]);
  });

  it('shows the round, the sticks, the wall and the dora', () => {
    new Board(root, pai).redraw(board({ jushu: 2, changbang: 1, lizhibang: 2 }));
    expect($('.score .jushu').textContent).toBe('とん 3 きょく');
    expect($('.score .changbang').textContent).toBe('1');
    expect($('.score .lizhibang').textContent).toBe('2');
    expect($('.score .chouma.b100').getAttribute('aria-label')).toBe(t().changbang);
    expect($('.score .chouma.b1000').getAttribute('aria-label')).toBe(t().lizhibang);
    expect($('.score .paishu').textContent).toBe(`${t().paishu}: 69`);
    expect(tiles($('.score .baopai'))).toEqual(['m1', '_', '_', '_', '_']);
    expect($('.defen .main').textContent).toBe('とん: 25000');
    expect($('.defen .main .feng').textContent).toBe('とん');
    expect($('.defen .main .sep').textContent).toBe(': ');
    expect($('.defen .main').classList.contains('lunban')).toBe(true);
    setLang('en');
    new Board(root, pai).redraw(board());
    expect($('.score .jushu').textContent).toBe('East 1');
  });

  it('wraps the river every six tiles, turns the riichi tile and hides called tiles', () => {
    const he = ['m1', 'm2_+', 'm3_*=', 'm4', ...Array(20).fill('p1')];
    new He($('.he.main'), pai, he).redraw();
    const dapai = $('.he.main .dapai');
    expect(tiles(dapai).slice(0, 3)).toEqual(['m1', 'm4', 'p1']);
    expect(tiles(dapai)).toHaveLength(22);
    // 鳴かれたリーチ牌の次の牌を横にする
    expect(tiles(dapai.querySelector('.lizhi')!)).toEqual(['m4']);
    expect($('.he.main .chouma').classList.contains('hide')).toBe(false);
    const breaks = [...dapai.children].flatMap((e, i) => (e.className === 'break' ? [i] : []));
    expect(breaks).toEqual([6, 13]);
  });

  it('shows four melds with the hand face down', () => {
    const fulou = ['m1-23', 'p550+', 's555=0', 'z1111'];
    new Board(root, pai).redraw(board({ shoupai: [open(['m1'], null, fulou), hidden(1, fulou), hidden(13), hidden(13)] }));
    expect($('.shoupai.main .fulou').children).toHaveLength(4);
    expect($('.shoupai.xiajia .fulou').children).toHaveLength(4);
    expect(tiles($('.shoupai.xiajia .bingpai'))).toEqual(['_']);
  });

  it('accepts the board before the deal', () => {
    const view = new Board(root, pai);
    view.update(undealt, { kaiju: { id: 0, qijia: 0 } });
    expect(tiles($('.shoupai.main'))).toEqual([]);
  });

  it('lights no seat after the game ends', () => {
    const view = new Board(root, pai);
    view.redraw(board());
    view.update(board({ lunban: -1 }), { jieju: {} } as wire.Msg);
    expect(document.querySelectorAll('.defen .lunban')).toHaveLength(0);
  });

  it('labels the riichi stick', () => {
    new He($('.he.main'), pai, ['m1_*']).redraw();
    expect($('.he.main .chouma').getAttribute('aria-label')).toBe(t().say_text.lizhi);
  });

  it('draws nothing from the board before the deal', () => {
    const view = new Board(root, pai);
    view.redraw(undealt);
    expect(tiles($('.shoupai.main'))).toEqual([]);
  });

  it('takes only a seat number as the viewpoint', () => {
    expectTypeOf<Board['viewpoint']>().toEqualTypeOf<0 | 1 | 2 | 3>();
  });

  it('marks the discarded tile and adds it to the river', () => {
    const view = new Board(root, pai);
    view.redraw(board());
    view.update(board({ lunban: 0 }), { dapai: { l: 0, p: 's8' } });
    expect($('.shoupai.main .pai.deleted').dataset.pai).toBe('s8');
    expect(tiles($('.he.main .dapai'))).toEqual(['s8']);
    view.update(board(), { dapai: { l: 0, p: 'm9_' } });
    expect($('.shoupai.main .zimo .pai').classList.contains('deleted')).toBe(true);
    view.update(board(), { dapai: { l: 1, p: 'z3' } });
    expect($('.shoupai.xiajia').querySelectorAll('.pai.deleted')).toHaveLength(1);
  });

  it('keeps the riichi stick while the riichi seat discards again', () => {
    const riichi = board({ he: [['m1_*'], [], [], []] });
    const view = new Board(root, pai);
    view.redraw(riichi);
    view.update(riichi, { dapai: { l: 0, p: 'm2_' } });
    expect($('.he.main .chouma').classList.contains('hide')).toBe(false);
  });

  it('draws the whole board again when a hand is dealt', () => {
    const view = new Board(root, pai);
    view.redraw(board({ he: [['m1'], ['m2'], [], []] }));
    view.update(board({ lunban: -1 }), { qipai: {} } as wire.Msg);
    expect(tiles($('.he.main .dapai'))).toEqual([]);
    expect(tiles($('.he.xiajia .dapai'))).toEqual([]);
  });

  it('keeps a say until the turn moves on', () => {
    const view = new Board(root, pai);
    view.redraw(board({ lunban: 1 }));
    const say = $('.say.main');
    view.say('peng', 0);
    expect(say.textContent).toBe(t().say_text.peng);
    view.update(board({ lunban: 0 }), { fulou: { l: 0, m: 'p555=' } });
    expect(say.classList.contains('fadeout')).toBe(false);
    view.update(board({ lunban: 0 }), { dapai: { l: 0, p: 'm1' } });
    expect(say.classList.contains('fadeout')).toBe(true);
    say.dispatchEvent(new Event('transitionend'));
    expect(say.classList.contains('hide')).toBe(true);
  });

  it('keeps a say shown again while the last one is fading', () => {
    const view = new Board(root, pai);
    view.redraw(board());
    view.say('lizhi', 0);
    view.update(board(), { dapai: { l: 0, p: 'm1_*' } });
    view.say('rong', 0);
    $('.say.main').dispatchEvent(new Event('transitionend'));
    expect($('.say.main').classList.contains('hide')).toBe(false);
  });

  const winner = open(['m4', 'm5', 'm6'], 'm7');
  const result = board({ shoupai: [board().shoupai[0], winner, hidden(13), hidden(13)] });
  const hule = { hule: { l: 1, shoupai: winner, baojia: null, fubaopai: null, defen: 1000, hupai: [], fenpei: [0, 0, 0, 0], hudi: [] } } as wire.Msg;

  it('opens the winning hand 400ms after the win', () => {
    vi.useFakeTimers();
    const view = new Board(root, pai);
    view.redraw(board({ lunban: 1 }));
    view.update({ ...result, lunban: 1 }, hule);
    const bingpai = $('.shoupai.xiajia .bingpai');
    vi.advanceTimersByTime(399);
    expect(tiles(bingpai)).toEqual(Array(13).fill('_'));
    vi.advanceTimersByTime(1);
    expect(tiles(bingpai)).toEqual(['m4', 'm5', 'm6', 'm7']);
  });

  it('forgets the pending win when the next hand is drawn', () => {
    vi.useFakeTimers();
    const view = new Board(root, pai);
    view.redraw(board({ lunban: 1 }));
    view.update({ ...result, lunban: 1 }, hule);
    view.redraw(board());
    vi.advanceTimersByTime(400);
    expect(tiles($('.shoupai.xiajia .bingpai'))).toEqual(Array(13).fill('_'));
  });

  it.each([
    ['Exhaustive', 0],
    ['TripleRong', 400],
  ] as const)('opens the hands of a %s draw', (name, delay) => {
    vi.useFakeTimers();
    const view = new Board(root, pai);
    view.redraw(board());
    const msg = { pingju: { name, shoupai: [null, winner, null, null], fenpei: [0, 0, 0, 0] } } as wire.Msg;
    view.update(result, msg);
    const bingpai = $('.shoupai.xiajia .bingpai');
    if (delay) {
      vi.advanceTimersByTime(delay - 1);
      expect(tiles(bingpai)).toEqual(Array(13).fill('_'));
    }
    vi.advanceTimersByTime(1);
    expect(tiles(bingpai)).toEqual(['m4', 'm5', 'm6', 'm7']);
  });
});

describe('sounds', () => {
  const played: AudioName[] = [];
  const make = () => new Board(root, pai, (name) => played.push(name));
  const winner = open(['m4', 'm5', 'm6'], 'm7');
  const win = (damanguan?: number) =>
    ({ hule: { l: 1, shoupai: winner, baojia: null, fubaopai: null, damanguan, defen: 32000, hupai: [], fenpei: [0, 0, 0, 0], hudi: [] } }) as wire.Msg;

  beforeEach(() => {
    played.length = 0;
  });

  it('calls in the voice of the player at that seat, also after the dealer moves', () => {
    const view = make();
    view.redraw(board({ player_id: [1, 2, 3, 0] }));
    view.say('rong', 0);
    view.redraw(board({ player_id: [2, 3, 0, 1] }));
    view.say('peng', 3);
    expect(played).toEqual(['1/rong', '1/peng']);
  });

  it('clacks on a discard', () => {
    const view = make();
    view.redraw(board());
    view.update(board({ lunban: 0 }), { dapai: { l: 0, p: 's8' } });
    expect(played).toEqual(['dapai']);
  });

  it.each([
    [1, ['gong']],
    [undefined, []],
  ])('sounds the gong 400ms after a win with damanguan %s', (damanguan, expected) => {
    vi.useFakeTimers();
    const view = make();
    view.redraw(board({ lunban: 1 }));
    view.update(board({ lunban: 1, shoupai: [board().shoupai[0], winner, hidden(13), hidden(13)] }), win(damanguan));
    vi.advanceTimersByTime(399);
    expect(played).toEqual([]);
    vi.advanceTimersByTime(1);
    expect(played).toEqual(expected);
  });
});

describe('scale', () => {
  it.each([
    [400, 'translate(0px, -140px) scale(0.5882352941176471)'],
    [800, ''],
  ])('fits the board into a %ipx screen', (height, transform) => {
    const el = root;
    Object.defineProperty(el, 'offsetHeight', { value: 680, configurable: true });
    Object.defineProperty(document.body, 'clientHeight', { value: height, configurable: true });
    Object.defineProperty($('#space'), 'offsetHeight', { value: height < 680 ? 100 : 0, configurable: true });
    scale(el, $('#space'));
    expect(el.style.transform).toBe(transform);
  });
});
