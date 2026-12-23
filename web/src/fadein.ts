// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang

const pending = new WeakMap<Element, () => void>();

function cancel(node: Element): void {
  const handler = pending.get(node);
  if (!handler) return;
  node.removeEventListener('transitionend', handler);
  pending.delete(node);
}

export function show(node: Element): void {
  cancel(node);
  node.classList.remove('hide', 'fadeout');
}

export function hide(node: Element): void {
  cancel(node);
  node.classList.add('hide', 'fadeout');
}

export function fadeOut(node: Element): void {
  cancel(node);
  const handler = () => {
    cancel(node);
    node.classList.add('hide');
  };
  pending.set(node, handler);
  node.addEventListener('transitionend', handler);
  node.classList.add('fadeout');
}
