import type * as wire from './generated/mahjong_wasm';

export function saved_rule(): wire.Rule | undefined {
  try {
    const rule: unknown = JSON.parse(localStorage.getItem('Majiang.rule') ?? 'null');
    if (typeof rule === 'object' && rule !== null && !Array.isArray(rule)) return rule as wire.Rule;
  } catch {
    // 読めなければ初期値で遊ぶ
  }
  return undefined;
}

// 値の不正は対局の作成で例外になる。そのときは初期値で遊ぶ
export function new_game<T>(create: (rule?: wire.Rule) => T): T {
  const rule = saved_rule();
  if (rule) {
    try {
      return create(rule);
    } catch (error) {
      console.warn(error);
    }
  }
  return create(undefined);
}
