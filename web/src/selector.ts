// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang

const selectors = new Map<string, () => void>();

export const modified = (ev: KeyboardEvent): boolean => ev.ctrlKey || ev.metaKey || ev.altKey;

export function setSelector(list: HTMLElement[], namespace: string, { focus, role = true }: { focus: number | null; role?: boolean }): void {
  clearSelector(namespace);
  const listeners = new AbortController();
  const { signal } = listeners;
  const selected = () => list.indexOf(document.activeElement as HTMLElement);
  // この一覧が出る前に押し始めた Enter では決めない
  let pressed = false;

  const roles = list.map((el) => el.getAttribute('role'));

  for (const el of list) {
    el.tabIndex = 0;
    if (role) el.setAttribute('role', 'button');
    el.addEventListener('mouseenter', () => el.focus(), { signal });
    el.addEventListener('mouseleave', () => el.blur(), { signal });
  }

  window.addEventListener(
    'keydown',
    (ev) => {
      if (modified(ev)) return;
      const i = selected();
      if (ev.key === 'Enter') {
        pressed ||= !ev.repeat;
        // ネイティブの <button> は keydown でもクリックになり、keyup と合わせて2回になる
        if (i >= 0) ev.preventDefault();
        return;
      }
      let next: number;
      if (['ArrowLeft', 'h', 'j'].includes(ev.key)) next = i < 0 ? list.length - 1 : Math.max(i - 1, 0);
      else if (['ArrowRight', 'l', 'k'].includes(ev.key)) next = i < 0 ? 0 : Math.min(i + 1, list.length - 1);
      else return;
      ev.preventDefault();
      list[next].focus();
    },
    { signal },
  );
  window.addEventListener(
    'keyup',
    (ev) => {
      if (ev.key !== 'Enter') return;
      const confirmed = pressed && !modified(ev);
      pressed = false;
      if (confirmed) list[selected()]?.click();
    },
    { signal },
  );

  selectors.set(namespace, () => {
    listeners.abort();
    list[selected()]?.blur();
    list.forEach((el, i) => {
      el.removeAttribute('tabindex');
      const before = roles[i];
      if (before === null) el.removeAttribute('role');
      else el.setAttribute('role', before);
    });
  });
  if (focus !== null) list.at(focus)?.focus();
}

export function clearSelector(namespace: string): void {
  selectors.get(namespace)?.();
  selectors.delete(namespace);
}
