import type { HudiItem, PingjuName, UtteranceName, YakuName } from '../generated/mahjong_wasm';
import { en } from './en';
import { ja } from './ja';

type Suit = 'm' | 'p' | 's';
type Digit = 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9;
export type PaiName = `${Suit}${Digit}` | `z${1 | 2 | 3 | 4 | 5 | 6 | 7}` | '_';

export type Lang = 'ja' | 'en';

export type Dictionary = {
  lang: string;
  title: string;
  start: string;
  rule: string;
  cpu: string;
  cansel_label: string;
  speed: string;
  pai: Record<PaiName, string>;
  suit: Record<Suit, string>;
  hupai: Record<YakuName, string>;
  pingju: Record<PingjuName, string>;
  hudi: Record<HudiItem, string>;
  hudi_gang: Record<'Ankezi' | 'FulouKezi', string>;
  total: string;
  roundup: string;
  yaojiu: string;
  zhongzhang: string;
  double: string;
  say_text: Record<UtteranceName, string>;
  button: Record<UtteranceName | 'cansel' | 'daopai' | 'pingju', string>;
  feng: [string, string, string, string];
  shu: [string, string, string, string];
  jushu: string;
  changbang: string;
  lizhibang: string;
  paishu: string;
  fanshu: string;
  fu: string;
  defen: string;
  shoupai: string;
  he: string;
  baopai: string;
  fubaopai: string;
  manguan: string;
  haneman: string;
  baiman: string;
  sanbaiman: string;
  damanguan: [string, string, string, string, string, string];
  no_hule: string;
  dummy_name: [string, string, string, string];
  summary: Record<'hule' | 'pingju' | 'baojia' | 'lizhi' | 'defen' | 'point', string>;
};

const dictionaries: Record<Lang, Dictionary> = { ja, en };
const STORAGE = 'lang';
const listeners: (() => void)[] = [];

function saved(): Lang {
  try {
    return localStorage.getItem(STORAGE) === 'en' ? 'en' : 'ja';
  } catch {
    return 'ja';
  }
}

let lang = saved();
document.documentElement.lang = lang;

export function t(): Dictionary {
  return dictionaries[lang];
}

export function setLang(next: Lang): void {
  lang = next;
  document.documentElement.lang = next;
  try {
    localStorage.setItem(STORAGE, next);
  } catch {
    // 保存できない環境でも、この回の表示は切り替える
  }
  for (const listener of listeners) listener();
}

export function onLangChange(fn: () => void): void {
  listeners.push(fn);
}
