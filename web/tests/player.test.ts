import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import html from '../index.html?raw';
import { Board } from '../src/board';
import type * as wire from '../src/generated/mahjong_wasm';
import { setLang, t } from '../src/i18n';
import { loadPai, type Pai } from '../src/pai';
import { Player } from '../src/player';
import { board } from './fixtures/boards';
import { keyup, press } from './fixtures/keys';

let pai: Pai;
let root: HTMLElement;
let player: Player;

beforeEach(async () => {
  vi.useFakeTimers();
  vi.stubGlobal('fetch', async () => new Response('', { status: 404 }));
  setLang('ja');
  pai = await loadPai();
  document.body.innerHTML = /<body>([\s\S]*)<\/body>/.exec(html)![1];
  root = $('#board > .board');
  new Board(root, pai).redraw(board());
  player = new Player(root, pai);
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

const zimo: wire.Msg = { zimo: { l: 0, p: 'm9' } };
const dapai: wire.Msg = { dapai: { l: 3, p: 'z1' } };
const none: wire.Reply = {};
const discards: wire.Reply[] = [{ dapai: 'm1' }, { dapai: 'z5' }, { dapai: 'm9_' }];

function ask(msg: wire.Msg, replies: wire.Reply[]) {
  const answer: { reply?: wire.Reply } = {};
  void player.action(msg, replies).then((reply) => (answer.reply = reply));
  return answer;
}

const settle = () => vi.advanceTimersByTimeAsync(0);
const tap = (selector: string) => $(selector).click();
const tile = (p: string) => `.shoupai.main .bingpai > .pai[data-pai="${p}"]`;
const drawn = '.shoupai.main .zimo .pai';

function shown(): string[] {
  if ($('.player-button').classList.contains('hide')) return [];
  return [...document.querySelectorAll<HTMLElement>('.player-button .button:not(.hide)')].map(
    (el) => el.classList[1],
  );
}

describe('Player', () => {
  it('answers at once when there is nothing to choose', async () => {
    const answer = ask(dapai, [none]);
    await settle();
    expect(answer.reply).toEqual(none);
    expect(shown()).toEqual([]);
  });

  it('discards at once when only one tile can be discarded', async () => {
    const answer = ask(zimo, [{ dapai: 'm9_' }]);
    await settle();
    expect(answer.reply).toEqual({ dapai: 'm9_' });
  });

  it('shows only the buttons of the offered replies', () => {
    ask(dapai, [{ hule: '-' }, { fulou: 'z1111=' }, { fulou: 'z111=' }, { fulou: 'm1-23' }, none]);
    expect(shown()).toEqual(['cansel', 'chi', 'peng', 'gang', 'rong']);
    expect($('.button.rong').textContent).toBe(t().button.rong);
  });

  it('shows the buttons of the own turn', () => {
    ask(zimo, [{ hule: '-' }, { daopai: '-' }, { gang: 'z1111' }, ...discards, { dapai: 'z5*' }]);
    expect(shown()).toEqual(['cansel', 'gang', 'lizhi', 'zimo', 'pingju']);
  });

  it('answers each question once even when a button is tapped twice', async () => {
    const first = ask(dapai, [{ fulou: 'z111=' }, none]);
    tap('.button.peng');
    tap('.button.peng');
    await settle();
    expect(first.reply).toEqual({ fulou: 'z111=' });
    expect(shown()).toEqual([]);
    const second = ask(dapai, [{ fulou: 'p555=' }, none]);
    await settle();
    expect(second.reply).toBeUndefined();
    tap('.button.peng');
    await settle();
    expect(second.reply).toEqual({ fulou: 'p555=' });
  });

  it.each(['.button.cansel', '#board > .board'])('passes when %s is tapped', async (selector) => {
    const answer = ask(dapai, [{ hule: '-' }, none]);
    tap(selector);
    await settle();
    expect(answer.reply).toEqual(none);
    expect(shown()).toEqual([]);
  });

  it.each([
    ['.button.daopai', {}],
    ['.button.cansel', { daopai: '-' }],
  ] as const)('answers the ready hand at the last tile with %s', async (selector, reply) => {
    const answer = ask(dapai, [{ daopai: '-' }, none]);
    tap(selector);
    await settle();
    expect(answer.reply).toEqual(reply);
  });

  it('holds the buttons back for 500ms after the own discard', async () => {
    ask(zimo, [{ dapai: 'm9_' }]);
    await settle();
    const answer = ask(dapai, [{ daopai: '-' }, none]);
    tap('#board > .board');
    await vi.advanceTimersByTimeAsync(499);
    expect(shown()).toEqual([]);
    expect(answer.reply).toBeUndefined();
    await vi.advanceTimersByTimeAsync(1);
    expect(shown()).toEqual(['cansel', 'daopai']);
  });

  it('lets only the riichi tiles be tapped after riichi', async () => {
    const answer = ask(zimo, [...discards, { dapai: 'z5*' }]);
    tap('.button.lizhi');
    tap(tile('m1'));
    await settle();
    expect(answer.reply).toBeUndefined();
    expect($(tile('z5')).classList.contains('blink')).toBe(true);
    tap(tile('z5'));
    await settle();
    expect(answer.reply).toEqual({ dapai: 'z5*' });
  });

  it('closes the buttons without passing and then takes the tapped tile', async () => {
    const answer = ask(zimo, [{ hule: '-' }, ...discards]);
    tap(drawn);
    await settle();
    expect(answer.reply).toBeUndefined();
    expect(shown()).toEqual([]);
    tap(drawn);
    await settle();
    expect(answer.reply).toEqual({ dapai: 'm9_' });
    expect($(drawn).classList.contains('dapai')).toBe(true);
  });

  it('discards the drawn tile when the riichi seat closes the buttons', async () => {
    const answer = ask(zimo, [{ gang: 'z1111' }, { dapai: 'm9_' }]);
    tap('.button.cansel');
    await settle();
    expect(answer.reply).toEqual({ dapai: 'm9_' });
  });

  it('ignores the tiles after answering', async () => {
    ask(zimo, discards);
    tap(tile('m1'));
    await settle();
    tap(tile('z5'));
    expect($(tile('z5')).classList.contains('dapai')).toBe(false);
    expect($(tile('z5')).getAttribute('role')).toBe('img');
  });

  it('asks which meld when there are two', async () => {
    const answer = ask(dapai, [{ fulou: 'm1-23' }, { fulou: 'm12-3' }, none]);
    tap('.button.chi');
    await settle();
    expect(answer.reply).toBeUndefined();
    const melds = document.querySelectorAll<HTMLElement>('.select-mianzi .mianzi');
    expect($('.select-mianzi').classList.contains('hide')).toBe(false);
    expect(melds).toHaveLength(2);
    melds[1].click();
    await settle();
    expect(answer.reply).toEqual({ fulou: 'm12-3' });
    expect($('.select-mianzi').classList.contains('hide')).toBe(true);
  });

  it.each(['hule', 'pingju', 'jieju'])('ignores a tap on %s until the result is open', async (kind) => {
    const answer = ask({ [kind]: {} } as unknown as wire.Msg, [none]);
    await vi.advanceTimersByTimeAsync(399);
    tap('#board > .board');
    await settle();
    expect(answer.reply).toBeUndefined();
    await vi.advanceTimersByTimeAsync(1);
    tap('#board > .board');
    await settle();
    expect(answer.reply).toEqual(none);
  });

  it('waits for a tap on jieju', async () => {
    const answer = ask({ jieju: {} } as unknown as wire.Msg, [none]);
    await vi.advanceTimersByTimeAsync(400);
    expect(answer.reply).toBeUndefined();
    tap('#board > .board');
    await settle();
    expect(answer.reply).toEqual(none);
  });
});

describe('Player with the keyboard', () => {
  const selected = () => document.activeElement as HTMLElement;

  it('selects the last button and passes with Escape', async () => {
    const answer = ask(dapai, [{ hule: '-' }, { fulou: 'z111=' }, none]);
    expect(selected().classList[1]).toBe('rong');
    press('Escape');
    await settle();
    expect(answer.reply).toEqual(none);
  });

  it('answers once when Enter is pressed twice', async () => {
    const first = ask(dapai, [{ fulou: 'z111=' }, none]);
    press('Enter');
    press('Enter');
    await settle();
    expect(first.reply).toEqual({ fulou: 'z111=' });
  });

  it('does nothing on Escape without the pass button', async () => {
    const answer = ask(zimo, discards);
    press('Escape');
    await settle();
    expect(answer.reply).toBeUndefined();
  });

  it('does not skip with an Escape pressed before the buttons appeared', async () => {
    const answer = ask(dapai, [{ hule: '-' }, none]);
    keyup('Escape');
    await settle();
    expect(answer.reply).toBeUndefined();
  });

  it('selects the last tile to discard', async () => {
    const answer = ask(zimo, discards);
    expect(selected()).toBe($(drawn));
    press('Enter');
    await settle();
    expect(answer.reply).toEqual({ dapai: 'm9_' });
  });

  it('does not discard with the Enter that declared riichi', async () => {
    const answer = ask(zimo, [...discards, { dapai: 'z5*' }]);
    expect(selected().classList[1]).toBe('lizhi');
    press('Enter');
    await settle();
    expect(answer.reply).toBeUndefined();
    expect(selected()).toBe($(tile('z5')));
  });

  it('selects no meld at first', async () => {
    const answer = ask(dapai, [{ fulou: 'm1-23' }, { fulou: 'm12-3' }, none]);
    press('Enter');
    press('Enter');
    await settle();
    expect(answer.reply).toBeUndefined();
    press('ArrowRight');
    press('Enter');
    await settle();
    expect(answer.reply).toEqual({ fulou: 'm1-23' });
  });

  it.each([
    ['hule', '.hule-dialog'],
    ['pingju', '.hule-dialog'],
    ['jieju', '.summary'],
  ])('takes Enter on %s from the same time as a tap', async (kind, result) => {
    $(result).classList.remove('hide');
    const answer = ask({ [kind]: {} } as unknown as wire.Msg, [none]);
    await vi.advanceTimersByTimeAsync(399);
    press('Enter');
    await settle();
    expect(answer.reply).toBeUndefined();
    await vi.advanceTimersByTimeAsync(1);
    expect($(result).getAttribute('role')).toBeNull();
    press('Enter');
    await settle();
    expect(answer.reply).toEqual(none);
  });
});
