import { CPUS } from './cpus';
import type * as wire from './generated/mahjong_wasm';

export const STORAGE = 'Majiang.cpus';

export function saved_cpus(): Required<wire.Cpus> {
  const cpus: Required<wire.Cpus> = { xiajia: '0201', duimian: '0201', shangjia: '0201' };
  const stored = localStorage.getItem(STORAGE);
  if (stored === null) return cpus;
  const saved = JSON.parse(stored) as Record<string, unknown> | null;
  for (const seat of Object.keys(cpus) as (keyof wire.Cpus)[]) {
    const cpu = saved?.[seat];
    if (typeof cpu !== 'string' || !Object.hasOwn(CPUS, cpu)) throw new Error(`invalid ${STORAGE}: ${stored}`);
    cpus[seat] = cpu as wire.Cpu;
  }
  return cpus;
}
