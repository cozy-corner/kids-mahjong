// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { Board } from './board';
import { hide, show } from './fadein';
import { run } from './game';
import init, { Game } from './generated/mahjong_wasm';
import { onLangChange, setLang, t } from './i18n';
import { en } from './i18n/en';
import { ja } from './i18n/ja';
import { loadPai } from './pai';
import { Player } from './player';
import { scale } from './scale';

function $<T extends HTMLElement = HTMLElement>(selector: string): T {
  return document.querySelector<T>(selector)!;
}

await init();
const pai = await loadPai();
const view = new Board($('#board > .board'), pai);
const player = new Player($('#board > .board'), pai);

const resize = () => scale($('#board'), $('#space'));

function label(): void {
  document.title = t().title;
  $('#title h1').textContent = t().title;
  $('#title .start').textContent = t().start;
}

async function start(): Promise<void> {
  hide($('#title'));
  show($('#board'));
  show($('#space'));
  resize();
  const game = new Game(crypto.getRandomValues(new BigUint64Array(1))[0]);
  try {
    await run(game, view, player, { speed: 3 });
  } finally {
    game.free();
    hide($('#board'));
    hide($('#space'));
    window.scrollTo(0, 0);
    show($('#title'));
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
window.addEventListener('resize', resize);
show($('#title'));
