import { afterEach, describe, expect, it, vi } from 'vitest';

async function load() {
  vi.resetModules();
  return import('../src/i18n');
}

function strings(value: unknown): string[] {
  return typeof value === 'string' ? [value] : Object.values(value as object).flatMap(strings);
}

afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
});

describe('i18n', () => {
  it('switches the language when localStorage throws', async () => {
    const fail = () => {
      throw new Error('denied');
    };
    vi.stubGlobal('localStorage', { getItem: fail, setItem: fail });
    const { setLang, t, onLangChange } = await load();
    const japanese = t().start;
    const listener = vi.fn();
    onLangChange(listener);
    setLang('en');
    expect(t().start).not.toBe(japanese);
    expect(listener).toHaveBeenCalledOnce();
  });

  it('keeps the chosen language', async () => {
    (await load()).setLang('en');
    expect((await load()).t().lang).toBe('English');
  });

  it('tells the page which language it shows', async () => {
    const { setLang } = await load();
    expect(document.documentElement.lang).toBe('ja');
    setLang('en');
    expect(document.documentElement.lang).toBe('en');
    document.documentElement.lang = '';
    await load();
    expect(document.documentElement.lang).toBe('en');
  });

  it('writes Japanese with hiragana, digits and symbols only', async () => {
    const { t } = await load();
    for (const text of strings(t())) expect(text).toMatch(/^[ぁ-ゖー0-9 ×・]*$/);
  });
});
