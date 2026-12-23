// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { t, type PaiName } from './i18n';

export type Pai = (p: string) => HTMLElement;

const NAMES: readonly string[] = [
  ...['m', 'p', 's'].flatMap((s) => Array.from({ length: 10 }, (_, n) => s + n)),
  ...Array.from({ length: 7 }, (_, n) => `z${n + 1}`),
  '_',
];

function src(name: PaiName, ext: string): string {
  return `/tiles/${name === '_' ? 'pai' : name}.${ext}`;
}

async function extension(): Promise<string | null> {
  try {
    const res = await fetch('/tiles/ext');
    const ext = res.ok ? await res.text() : '';
    return /^[a-z0-9]+$/.test(ext) ? ext : null;
  } catch {
    return null;
  }
}

function readable(url: string): Promise<boolean> {
  return new Promise((resolve) => {
    const image = new Image();
    image.onload = () => resolve(true);
    image.onerror = () => resolve(false);
    image.src = url;
  });
}

function span(className: string, text: string): HTMLElement {
  const el = document.createElement('span');
  el.className = className;
  el.textContent = text;
  return el;
}

function placeholder(name: PaiName): HTMLElement {
  const el = span('pai kari', '');
  el.setAttribute('role', 'img');
  el.setAttribute('aria-label', t().pai[name]);
  const suit = name[0];
  if (suit === 'm' || suit === 'p' || suit === 's') {
    const red = name[1] === '0';
    if (red) el.classList.add('hongpai');
    el.append(span('num', red ? '5' : name[1]), span(`suit ${suit}`, t().suit[suit]));
  } else if (suit === 'z') {
    el.append(span('zi', t().pai[name]));
  } else {
    el.classList.add('ura');
  }
  return el;
}

export async function loadPai(): Promise<Pai> {
  const ext = await extension();
  const loaded = new Set<string>();
  if (ext) {
    await Promise.all(
      NAMES.map(async (name) => {
        if (await readable(src(name as PaiName, ext))) loaded.add(name);
      }),
    );
  }
  return (p) => {
    const name = p.slice(0, 2) as PaiName;
    if (!NAMES.includes(name)) throw new Error(`not a tile: ${p}`);
    if (!ext || !loaded.has(name)) {
      const el = placeholder(name);
      el.dataset.pai = name;
      return el;
    }
    const img = document.createElement('img');
    img.className = 'pai';
    img.dataset.pai = name;
    img.src = src(name, ext);
    img.alt = t().pai[name];
    return img;
  };
}
