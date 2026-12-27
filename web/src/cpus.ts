import type * as wire from './generated/mahjong_wasm';
import type { Lang } from './i18n';

export const CPUS: Record<wire.Cpu, Record<Lang, { name: string; description: string }>> = {
  '0102': {
    ja: { name: 'かめ', description: '鳴かない。リーチには守る' },
    en: { name: 'Tortoise', description: 'Never calls; defends against riichi' },
  },
  '0201': {
    ja: { name: 'きつね', description: '役があるときに鳴き、リーチには守る' },
    en: { name: 'Fox', description: 'Calls when it keeps a yaku; defends against riichi' },
  },
};
