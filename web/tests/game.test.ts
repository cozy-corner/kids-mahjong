import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { run } from '../src/game';
import type * as wire from '../src/generated/mahjong_wasm';
import { board as model } from './fixtures/boards';

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  vi.useRealTimers();
});

function output(msg: wire.Msg | null, change: Partial<wire.StepOutput> = {}): wire.StepOutput {
  return {
    events: msg ? [{ msg, board: model() }] : [],
    utterances: [],
    replies: [{}],
    finished: false,
    ...change,
  };
}

const dapai: wire.Msg = { dapai: { l: 0, p: 'm1' } };
const finished = output(null, { replies: [], finished: true });

function start(...outputs: wire.StepOutput[]) {
  const log: string[] = [];
  const game = {
    step: vi.fn((_reply?: wire.Reply) => outputs.shift()!),
  };
  const view = {
    update: vi.fn((_board: wire.Board, msg: wire.Msg) => void log.push(Object.keys(msg)[0])),
    say: vi.fn((name: wire.UtteranceName) => void log.push(name)),
  };
  const player = { action: vi.fn(async (): Promise<wire.Reply> => ({})) };
  const state = { done: false };
  void run(game, view, player, { speed: 3 }).then(() => (state.done = true));
  return { game, view, player, log, state };
}

describe('run', () => {
  it('says first and changes the board 600ms later', async () => {
    const { log } = start(output(dapai, { utterances: [{ name: 'rong', l: 1 }] }), finished);
    await vi.advanceTimersByTimeAsync(599);
    expect(log).toEqual(['rong']);
    await vi.advanceTimersByTimeAsync(1);
    expect(log).toEqual(['rong', 'dapai']);
  });

  it('steps no sooner than the dwell even when the reply is ready', async () => {
    const { game } = start(output(dapai), finished);
    await vi.advanceTimersByTimeAsync(599);
    expect(game.step).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(2);
    expect(game.step).toHaveBeenCalledTimes(2);
    expect(game.step).toHaveBeenLastCalledWith({});
  });

  it('steps in a later task than the reply, so one tap answers one question', async () => {
    const { game, player } = start(output(dapai, { utterances: [{ name: 'rong', l: 1 }] }), finished);
    let answer!: (reply: wire.Reply) => void;
    player.action.mockImplementation(() => new Promise((resolve) => (answer = resolve)));
    await vi.advanceTimersByTimeAsync(1200);
    answer({});
    for (let i = 0; i < 10; i++) await Promise.resolve();
    expect(game.step).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(1);
    expect(game.step).toHaveBeenCalledTimes(2);
  });

  it('adds no dwell after the start and the end of a hand', async () => {
    const msgs = ['kaiju', 'hule', 'pingju', 'jieju'].map((k) => output({ [k]: {} } as unknown as wire.Msg));
    const { game, state } = start(...msgs, finished);
    await vi.advanceTimersByTimeAsync(10);
    expect(game.step).toHaveBeenCalledTimes(5);
    expect(state.done).toBe(true);
  });

  it('reads the speed at each notice', async () => {
    const pref = { speed: 1 };
    const queue = [output(dapai), output(dapai), finished];
    const game = { step: vi.fn(() => queue.shift()!) };
    const view = { update: () => {}, say: () => {} };
    const done = run(game, view, { action: async () => ({}) }, pref);
    await vi.advanceTimersByTimeAsync(100);
    pref.speed = 5;
    await vi.advanceTimersByTimeAsync(102);
    expect(game.step).toHaveBeenCalledTimes(2);
    await vi.advanceTimersByTimeAsync(500);
    expect(game.step).toHaveBeenCalledTimes(2);
    await vi.advanceTimersByTimeAsync(600);
    expect(game.step).toHaveBeenCalledTimes(3);
    await done;
  });

  it('asks about the last notice and resolves when the game is over', async () => {
    const zimo: wire.Msg = { gangzimo: { l: 0, p: 'm1' } };
    const two = output(null, { events: [{ msg: { kaigang: { baopai: 'm1' } }, board: model() }, { msg: zimo, board: model() }] });
    const { player, log, state } = start(two, finished);
    await vi.advanceTimersByTimeAsync(601);
    expect(log).toEqual(['kaigang', 'gangzimo']);
    expect(player.action).toHaveBeenCalledExactlyOnceWith(zimo, [{}]);
    expect(state.done).toBe(true);
  });
});
