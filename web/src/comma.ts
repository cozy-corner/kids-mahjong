// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
export function comma(n: number): string {
  return String(n).replace(/(\d)(\d{3})$/, '$1,$2');
}

/** 点の増減。増えも減りもしなければ空。 */
export function diff_text(diff: number): string {
  if (diff > 0) return `+${comma(diff)}`;
  if (diff < 0) return comma(diff);
  return '';
}
