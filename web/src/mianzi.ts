// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { t } from './i18n';
import type { Pai } from './pai';

function span(className: string, ...children: HTMLElement[]): HTMLElement {
  const el = document.createElement('span');
  el.className = className;
  el.append(...children);
  return el;
}

export function mianzi(pai: Pai): (m: string) => HTMLElement {
  return (m) => {
    const s = m[0];
    const nn = m.match(/\d/g)!;
    const p = (n: string) => pai(s + n);
    const el = span('mianzi');
    if (m.replaceAll('0', '5').match(/^[mpsz](\d)\1\1\1$/)) {
      el.setAttribute('aria-label', t().say_text.gang);
      el.append(pai('_'), p(nn[2]), p(nn[3]), pai('_'));
    } else if (m.replaceAll('0', '5').match(/^[mpsz](\d)\1\1/)) {
      const jiagang = /[+=-]\d$/.test(m);
      const d = m.match(/[+=-]/)![0];
      const pai_s = p(nn[0]);
      const pai_r = span('rotate', ...nn.slice(jiagang ? -2 : -1).map(p));
      const pai_l = nn.slice(1, !jiagang && nn.length === 4 ? 3 : 2).map(p);
      el.setAttribute('aria-label', nn.length === 4 ? t().say_text.gang : t().say_text.peng);
      if (d === '+') el.append(pai_s, ...pai_l, pai_r);
      if (d === '=') el.append(pai_s, pai_r, ...pai_l);
      if (d === '-') el.append(pai_r, pai_s, ...pai_l);
    } else {
      const called = m.match(/\d(?=-)/)![0];
      const own = m.match(/\d(?!-)/g)!;
      el.setAttribute('aria-label', t().say_text.chi);
      el.append(span('rotate', p(called)), ...own.map(p));
    }
    return el;
  };
}
