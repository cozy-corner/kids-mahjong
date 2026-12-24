// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import type * as wire from './generated/mahjong_wasm';
import type { Player } from './player';

type Game = { step(reply?: wire.Reply): wire.StepOutput };
type View = {
  update(board: wire.Board, msg: wire.Msg): unknown;
  say(name: wire.UtteranceName, l: number): void;
};

function delay(timeout: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, timeout));
}

export async function run(
  game: Game,
  board: View,
  player: Pick<Player, 'action'>,
  pref: { readonly speed: number },
): Promise<void> {
  let reply: wire.Reply | undefined;
  for (;;) {
    const { events, utterances, replies, finished } = game.step(reply);
    const dwell = pref.speed * 200;
    if (utterances.length) {
      for (const { name, l } of utterances) board.say(name, l);
      await delay(Math.max(500, dwell));
    }
    for (const { msg, board: model } of events) board.update(model, msg);
    if (finished) return;

    const { msg } = events.at(-1)!;
    const ends = ['kaiju', 'hule', 'pingju', 'jieju'].some((key) => key in msg);
    [reply] = await Promise.all([player.action(msg, replies), delay(ends ? 0 : dwell)]);
    // タップの配送の途中で次の問いを出すと、同じタップがその問いにも答える
    await delay(0);
  }
}
