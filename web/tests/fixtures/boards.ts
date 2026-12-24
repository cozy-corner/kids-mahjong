import type * as wire from '../../src/generated/mahjong_wasm';

export function hidden(concealed: number, fulou: string[] = []): wire.Shoupai {
  return { bingpai: new Array(concealed).fill('_'), zimo: null, fulou, lizhi: false };
}

export function open(bingpai: string[], zimo: string | null = null, fulou: string[] = []): wire.Shoupai {
  return { bingpai, zimo, fulou, lizhi: false };
}

/** 席0が自席で起家の、配牌直後の卓。 */
export function board(change: Partial<wire.Board> = {}): wire.Board {
  return {
    zhuangfeng: 0,
    jushu: 0,
    changbang: 0,
    lizhibang: 0,
    defen: [25000, 25000, 25000, 25000],
    player_id: [0, 1, 2, 3],
    lunban: 0,
    shan: { paishu: 69, baopai: ['m1'], fubaopai: null },
    shoupai: [
      open(['m1', 'm2', 'm3', 'p0', 'p5', 's7', 's8', 's9', 'z1', 'z1', 'z5', 'z6', 'z7'], 'm9'),
      hidden(13),
      hidden(13),
      hidden(13),
    ],
    he: [[], [], [], []],
    ...change,
  };
}

/** 配牌の前の卓。 */
export const undealt: wire.Board = board({
  defen: [0, 0, 0, 0],
  lunban: -1,
  shan: null,
  shoupai: [],
  he: [],
});

/** index.html の body を置いて、盤の要素を返す。 */
export function mount(html: string): HTMLElement {
  document.body.innerHTML = /<body>([\s\S]*)<\/body>/.exec(html)![1];
  return document.querySelector<HTMLElement>('#board > .board')!;
}
