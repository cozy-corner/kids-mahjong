import { afterEach, describe, expect, it, vi } from 'vitest';
import { saved_cpus } from '../src/saved_cpus';

afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
});

describe('saved_cpus', () => {
  it('uses 0201 for every seat when nothing is saved', () => {
    expect(saved_cpus()).toEqual({ xiajia: '0201', duimian: '0201', shangjia: '0201' });
  });

  it('reads the saved CPU of each seat', () => {
    localStorage.setItem('Majiang.cpus', '{"xiajia":"0102","duimian":"0201","shangjia":"0102"}');
    expect(saved_cpus()).toEqual({ xiajia: '0102', duimian: '0201', shangjia: '0102' });
  });

  it.each([
    '{',
    'null',
    '3',
    '[]',
    '{"xiajia":"0102","duimian":"0201"}',
    '{"xiajia":"0102","duimian":"9999","shangjia":"0201"}',
    '{"xiajia":"0102","duimian":"0201","shangjia":"toString"}',
  ])('throws on the saved %s', (stored) => {
    localStorage.setItem('Majiang.cpus', stored);
    expect(() => saved_cpus()).toThrow();
  });

  it('throws when localStorage throws', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('denied');
      },
      clear: () => {},
    });
    expect(() => saved_cpus()).toThrow('denied');
  });
});
