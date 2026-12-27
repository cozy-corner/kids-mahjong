// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { loadAudio, loadCredits } from './audio';
import { Board } from './board';
import { hide, show } from './fadein';
import { run } from './game';
import { GameCtl } from './gamectl';
import init, { Game } from './generated/mahjong_wasm';
import type * as wire from './generated/mahjong_wasm';
import { onLangChange, setLang, t } from './i18n';
import { en } from './i18n/en';
import { ja } from './i18n/ja';
import { loadPai } from './pai';
import { Player } from './player';
import { saved_cpus } from './saved_cpus';
import { new_game } from './saved_rule';
import { scale } from './scale';
import { clearSelector, setSelector } from './selector';

function $<T extends HTMLElement = HTMLElement>(selector: string): T {
  return document.querySelector<T>(selector)!;
}

await init();
const pai = await loadPai();
const view = new Board($('#board > .board'), pai, loadAudio());
const player = new Player($('#board > .board'), pai);

const resize = () => scale($('#board'), $('#space'));
const ctl = new GameCtl($('#board > .controller'), 'Majiang.pref');

function label(): void {
  document.title = t().title;
  $('#title h1').textContent = t().title;
  $('#title .start').textContent = t().start;
  $('#title .rule').textContent = t().rule;
  $('#title .cpu').textContent = t().cpu;
}

function title(): void {
  show($('#title'));
  setSelector([...document.querySelectorAll<HTMLElement>('#title button')], 'title', { focus: 0 });
}

async function start(): Promise<void> {
  clearSelector('title');
  hide($('#title'));
  show($('#board'));
  show($('#space'));
  resize();
  ctl.redraw();
  const paipu: wire.Msg[] = [];
  const board = {
    update(model: wire.Board, msg: wire.Msg) {
      paipu.push(msg);
      view.update(model, msg);
      if ('jieju' in msg) view.summary(paipu);
    },
    say: (name: wire.UtteranceName, l: number) => view.say(name, l),
  };
  const seed = crypto.getRandomValues(new BigUint64Array(1))[0];
  const cpus = saved_cpus();
  const game = new_game((rule) => new Game(seed, rule, cpus));
  try {
    await run(game, board, player, ctl);
  } finally {
    game.free();
    hide($('#board'));
    hide($('#space'));
    window.scrollTo(0, 0);
    title();
  }
}

for (const [lang, dictionary] of [['ja', ja], ['en', en]] as const) {
  const button = $(`#title .lang [data-lang="${lang}"]`);
  button.textContent = dictionary.lang;
  button.onclick = () => setLang(lang);
}
onLangChange(label);
label();
$('#title .start').onclick = () => void start();
$('#title .rule').onclick = () => location.assign('rule.html');
$('#title .cpu').onclick = () => location.assign('cpu.html');
window.addEventListener('resize', resize);
void loadCredits().then((text) => ($('#title .credits').textContent = text));
title();
