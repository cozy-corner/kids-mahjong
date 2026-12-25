// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import type { Viewpoint } from './board';
import type * as wire from './generated/mahjong_wasm';

export type AudioName = 'dapai' | 'gong' | `${Viewpoint}/${wire.UtteranceName}`;
export type Audio = (name: AudioName) => void;

const SEATS = [0, 1, 2, 3] as const;
const UTTERANCES: readonly wire.UtteranceName[] = ['chi', 'peng', 'gang', 'lizhi', 'rong', 'zimo'];
const NAMES: readonly AudioName[] = [
  'dapai',
  'gong',
  ...SEATS.flatMap((id) => UTTERANCES.map((name) => `${id}/${name}` as const)),
];

/** 読み込みは裏で進む。まだ読めていない音は鳴らさない。 */
export function loadAudio(create: () => AudioContext = () => new AudioContext()): Audio {
  let context: AudioContext;
  try {
    context = create();
  } catch {
    return () => {};
  }

  // ブラウザは、操作の中で resume するまで鳴らさない。画面を消して戻った後も同じ
  const resume = () => {
    if (context.state !== 'running') void context.resume().catch(() => {});
  };
  for (const type of ['pointerup', 'touchend', 'keydown']) window.addEventListener(type, resume, { capture: true });

  const buffers = new Map<AudioName, AudioBuffer>();
  const load = async (name: AudioName) => {
    try {
      const res = await fetch(`/sounds/${name}`);
      if (res.ok) buffers.set(name, await context.decodeAudioData(await res.arrayBuffer()));
    } catch {
      // 読めない音は鳴らさない
    }
  };
  for (const name of NAMES) void load(name);

  return (name) => {
    const buffer = buffers.get(name);
    // 止まっている間に start すると、戻った時にまとめて鳴る
    if (!buffer || context.state !== 'running') return;
    const source = context.createBufferSource();
    source.buffer = buffer;
    source.connect(context.destination);
    source.start();
  };
}

export async function loadCredits(): Promise<string> {
  try {
    const res = await fetch('/sounds/credits');
    return res.ok ? await res.text() : '';
  } catch {
    return '';
  }
}
