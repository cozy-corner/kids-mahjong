import { afterEach, describe, expect, it, vi } from 'vitest';
import html from '../cpu.html?raw';
import { setup } from '../src/cpu';

const select = (seat: string) => document.querySelector<HTMLSelectElement>(`select[name="${seat}"]`)!;
const description = (seat: string) => select(seat).parentElement!.querySelector('.description')!.textContent;
const submit = () => document.querySelector<HTMLButtonElement>('button[type="submit"]')!.click();
const message = () => document.querySelector('.message')!;

function choose(seat: string, value: string) {
  select(seat).value = value;
  select(seat).dispatchEvent(new Event('change', { bubbles: true }));
}

function open() {
  document.body.innerHTML = /<body[^>]*>([\s\S]*)<\/body>/.exec(html)![1];
  setup(document.body);
}

const leaving = () => {
  const event = new Event('beforeunload', { cancelable: true });
  window.dispatchEvent(event);
  return event.defaultPrevented;
};

afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
  document.documentElement.lang = 'ja';
});

describe('cpu page', () => {
  it('offers the CPUs by name for every seat', () => {
    open();
    for (const seat of ['xiajia', 'duimian', 'shangjia']) {
      expect([...select(seat).options].map((o) => [o.value, o.textContent])).toEqual([
        ['0102', '0102'],
        ['0201', '0201'],
      ]);
      expect(select(seat).value).toBe('0201');
      expect(description(seat)).toBe('役があるときに鳴き、リーチには守る');
    }
  });

  it('names the seats as Majiang does', () => {
    open();
    expect([...document.querySelectorAll('label')].map((e) => e.textContent)).toEqual(['下家', '対面', '上家']);
  });

  it('describes the chosen CPU', () => {
    open();
    choose('duimian', '0102');
    expect(description('duimian')).toBe('鳴かない。リーチには守る');
  });

  it('saves the choice and shows it next time', () => {
    open();
    choose('xiajia', '0102');
    expect(leaving()).toBe(true);
    submit();
    expect(leaving()).toBe(false);
    expect(message().classList.contains('hide')).toBe(false);
    expect(JSON.parse(localStorage.getItem('Majiang.cpus')!)).toEqual({ xiajia: '0102', duimian: '0201', shangjia: '0201' });
    open();
    expect(select('xiajia').value).toBe('0102');
    expect(description('xiajia')).toBe('鳴かない。リーチには守る');
  });

  it('scrolls to the message after saving', () => {
    open();
    const scroll = vi.fn();
    (message() as HTMLElement).scrollIntoView = scroll;
    submit();
    expect(scroll).toHaveBeenCalledWith({ block: 'nearest' });
  });

  it('says nothing was changed when it cannot save', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => null,
      setItem: () => {
        throw new Error('denied');
      },
      clear: () => {},
    });
    open();
    submit();
    expect(message().classList.contains('hide')).toBe(true);
  });

  it('speaks English', () => {
    document.documentElement.lang = 'en';
    open();
    expect(select('xiajia').options[0].textContent).toBe('0102');
    expect(description('xiajia')).toBe('Calls when it keeps a yaku; defends against riichi');
    expect(document.querySelector('h1')!.textContent).toBe('CPU settings');
  });
});
