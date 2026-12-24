// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import type { Viewpoint } from './board';
import { comma, diff_text } from './comma';
import type * as wire from './generated/mahjong_wasm';
import { t } from './i18n';

type Qipai = Extract<wire.Msg, { qipai: object }>['qipai'];
type Hule = Extract<wire.Msg, { hule: object }>;
type Pingju = Extract<wire.Msg, { pingju: object }>;

/** 1局分の通知。 */
type Log = { qipai: Qipai; data: wire.Msg[] };

function split(paipu: wire.Msg[]): Log[] {
  const logs: Log[] = [];
  for (const msg of paipu) {
    if ('qipai' in msg) logs.push({ qipai: msg.qipai, data: [] });
    else logs.at(-1)?.data.push(msg);
  }
  return logs;
}

/** リーチが成立した門風。 */
function lizhi_of(data: wire.Msg[]): boolean[] {
  const lizhi = [false, false, false, false];
  let lunban: number | null = null;
  for (const msg of data) {
    if (lunban !== null) {
      const cancelled = 'hule' in msg || ('pingju' in msg && msg.pingju.name === 'TripleRon');
      if (!cancelled) lizhi[lunban] = true;
      lunban = null;
    }
    if ('dapai' in msg && msg.dapai.p.endsWith('*')) lunban = msg.dapai.l;
  }
  return lizhi;
}

function element(tag: string, className: string, text = ''): HTMLElement {
  const el = document.createElement(tag);
  el.className = className;
  el.textContent = text;
  return el;
}

function diff_cell(last: (Hule | Pingju)[], l: number, lizhi: boolean): HTMLElement {
  const diff = element('span', 'diff');
  let n = 0;
  for (const msg of last) {
    n += ('hule' in msg ? msg.hule : msg.pingju).fenpei[l];
    if (!('hule' in msg)) continue;
    if (msg.hule.baojia === l) diff.classList.add('baojia');
    if (msg.hule.l === l) diff.classList.add('hule');
  }
  diff.textContent = diff_text(n);
  const back = element('td', 'back');
  back.append(diff, element('span', 'lizhi', lizhi ? '*' : ''));
  return back;
}

function last_text(last: (Hule | Pingju)[]): string {
  if (!last.length) return '−';
  const msg = last[0];
  if ('pingju' in msg) return t().summary.pingju;
  return msg.hule.baojia === null ? t().say_text.zimo : t().say_text.rong;
}

function r_diff({ qipai, data }: Log, qijia: number, viewpoint: Viewpoint): HTMLElement {
  const { feng, shu, jushu, changbang } = t();
  const last = data.filter((msg): msg is Hule | Pingju => 'hule' in msg || 'pingju' in msg);
  const lizhi = lizhi_of(data);
  const row = element('tr', 'r_diff');
  row.append(
    element('th', 'jushu', [feng[qipai.zhuangfeng], shu[qipai.jushu], jushu].filter(Boolean).join(' ')),
    element('th', 'changbang', `${qipai.changbang} ${changbang}`),
    element('th', 'last', last_text(last)),
  );
  for (let i = 0; i < 4; i++) {
    const l = (viewpoint + 4 - qijia + 4 - qipai.jushu + i) % 4;
    const back = diff_cell(last, l, lizhi[l]);
    if (l === 0) back.classList.add('zhuangjia');
    row.append(back);
  }
  return row;
}

function totals(root: HTMLElement, jieju: Extract<wire.Msg, { jieju: object }>['jieju'], viewpoint: Viewpoint): void {
  const defen = root.querySelectorAll('.r_defen .defen');
  const point = root.querySelectorAll('.r_point .point');
  for (let i = 0; i < 4; i++) {
    const id = (viewpoint + i) % 4;
    defen[i].textContent = comma(jieju.defen[id]);
    defen[i].classList.toggle('plus', jieju.rank[id] === 1);
    defen[i].classList.toggle('minus', jieju.defen[id] < 0);
    const n = Number(jieju.point[id]);
    point[i].textContent = `${n > 0 ? '+' : ''}${jieju.point[id]}`;
    point[i].classList.toggle('plus', n > 0);
    point[i].classList.toggle('minus', n < 0);
  }
}

export function summary(root: HTMLElement, paipu: wire.Msg[], viewpoint: Viewpoint): void {
  root.querySelectorAll('.r_player .player').forEach((el, i) => (el.textContent = t().dummy_name[i]));

  let qijia = 0;
  for (const msg of paipu) if ('kaiju' in msg) qijia = msg.kaiju.qijia;
  root.querySelector('.body')!.replaceChildren(...split(paipu).map((l) => r_diff(l, qijia, viewpoint)));

  for (const msg of paipu) if ('jieju' in msg) totals(root, msg.jieju, viewpoint);
}
