function send(type: 'keydown' | 'keyup', key: string, init: KeyboardEventInit = {}): KeyboardEvent {
  const ev = new KeyboardEvent(type, { key, bubbles: true, cancelable: true, ...init });
  window.dispatchEvent(ev);
  return ev;
}

export const keydown = (key: string, init?: KeyboardEventInit) => send('keydown', key, init);
export const keyup = (key: string, init?: KeyboardEventInit) => send('keyup', key, init);

export function press(key: string, init?: KeyboardEventInit): KeyboardEvent {
  const ev = keydown(key, init);
  keyup(key, init);
  return ev;
}
