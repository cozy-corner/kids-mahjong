import type * as wire from './generated/mahjong_wasm';
import type { Lang } from './i18n';

export const CPUS: Record<wire.Cpu, Record<Lang, string>> = {
  '0102': {
    ja: '鳴かない。リーチには守る',
    en: 'Never calls; defends against riichi',
  },
  '0201': {
    ja: '役があるときに鳴き、リーチには守る',
    en: 'Calls when it keeps a yaku; defends against riichi',
  },
};
