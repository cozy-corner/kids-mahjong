import { afterEach, describe, expect, it, vi } from 'vitest';
import { saved_cpus } from '../src/saved_cpus';

const DEFAULT = { xiajia: '0201', duimian: '0201', shangjia: '0201' };

afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
});

describe('saved_cpus', () => {
  it('uses 0201 for every seat when nothing is saved', () => {
    expect(saved_cpus()).toEqual(DEFAULT);
  });

  it.each(['{', 'null', '3', '[]'])('ignores the saved %s', (stored) => {
    localStorage.setItem('Majiang.cpus', stored);
    expect(saved_cpus()).toEqual(DEFAULT);
  });

  it('falls back seat by seat', () => {
    localStorage.setItem('Majiang.cpus', '{"xiajia":"0102","duimian":"9999","shangjia":"toString"}');
    expect(saved_cpus()).toEqual({ ...DEFAULT, xiajia: '0102' });
  });

  it('uses 0201 when localStorage throws', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('denied');
      },
      clear: () => {},
    });
    expect(saved_cpus()).toEqual(DEFAULT);
  });
});
