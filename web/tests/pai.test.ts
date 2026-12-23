import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { setLang, t } from '../src/i18n';
import { loadPai } from '../src/pai';

const NAMES = [
  ...['m', 'p', 's'].flatMap((s) => Array.from({ length: 10 }, (_, n) => s + n)),
  ...Array.from({ length: 7 }, (_, n) => `z${n + 1}`),
  '_',
];

// happy-dom は画像を読まず load も error も起こさないので、差し替える
function stubTiles(ext: string | null, readable: (src: string) => boolean) {
  const requested: string[] = [];
  vi.stubGlobal('fetch', async () =>
    ext === null ? new Response('', { status: 404 }) : new Response(ext),
  );
  vi.stubGlobal(
    'Image',
    class {
      onload?: () => void;
      onerror?: () => void;
      set src(src: string) {
        requested.push(src);
        queueMicrotask(() => (readable(src) ? this.onload?.() : this.onerror?.()));
      }
    },
  );
  return requested;
}

beforeEach(() => setLang('ja'));
afterEach(() => vi.unstubAllGlobals());

describe('loadPai', () => {
  it.each([null, 'xyz'])('shows placeholders when no tile can be read (ext %s)', async (ext) => {
    stubTiles(ext, () => false);
    const pai = await loadPai();
    for (const p of NAMES) {
      const el = pai(p);
      expect(el.tagName).not.toBe('IMG');
      expect(el.classList.contains('pai')).toBe(true);
      expect(el.dataset.pai).toBe(p);
      expect(el.getAttribute('aria-label')).toBe(t().pai[p as 'm1']);
    }
  });

  it('asks for no image when the extension is not a plain word', async () => {
    const requested = stubTiles('<!doctype html>', () => true);
    const pai = await loadPai();
    expect(requested).toEqual([]);
    expect(pai('m1').tagName).not.toBe('IMG');
  });

  it('uses an image only for the tiles that can be read', async () => {
    stubTiles('xyz', (src) => src === '/tiles/m1.xyz');
    const pai = await loadPai();
    for (const p of NAMES) expect(pai(p).tagName === 'IMG').toBe(p === 'm1');
    expect(pai('m1').getAttribute('src')).toBe('/tiles/m1.xyz');
    expect(pai('m1').getAttribute('alt')).toBe(t().pai.m1);
  });

  it('reads the back from pai.<ext>', async () => {
    stubTiles('xyz', () => true);
    const pai = await loadPai();
    expect(pai('_').getAttribute('src')).toBe('/tiles/pai.xyz');
  });

  it('shows a placeholder for the back only when only the back is missing', async () => {
    stubTiles('xyz', (src) => src !== '/tiles/pai.xyz');
    const pai = await loadPai();
    for (const p of NAMES) expect(pai(p).tagName === 'IMG').toBe(p !== '_');
  });

  it('takes the tile from a discard with marks, as a new element each time', async () => {
    stubTiles(null, () => false);
    const pai = await loadPai();
    expect(pai('m0_*').dataset.pai).toBe('m0');
    expect(pai('m1')).not.toBe(pai('m1'));
    expect(pai('m0').classList.contains('hongpai')).toBe(true);
    expect(pai('m5').classList.contains('hongpai')).toBe(false);
  });

  it('names the tile in the language chosen at the time', async () => {
    stubTiles(null, () => false);
    const pai = await loadPai();
    const ja = pai('z1').getAttribute('aria-label');
    setLang('en');
    expect(pai('z1').getAttribute('aria-label')).not.toBe(ja);
  });
});
