import { afterEach, describe, expect, it, vi } from 'vitest';
import { new_game, saved_rule } from '../src/saved_rule';

afterEach(() => {
  vi.unstubAllGlobals();
  localStorage.clear();
});

describe('saved_rule', () => {
  it('has no rule when nothing is saved', () => {
    expect(saved_rule()).toBeUndefined();
  });

  it('reads Majiang.rule', () => {
    localStorage.setItem('Majiang.rule', '{"場数":1}');
    expect(saved_rule()).toEqual({ 場数: 1 });
  });

  it.each(['{', 'null', '3', '[]'])('ignores the saved %s', (stored) => {
    localStorage.setItem('Majiang.rule', stored);
    expect(saved_rule()).toBeUndefined();
  });

  it('has no rule when localStorage throws', () => {
    vi.stubGlobal('localStorage', {
      getItem: () => {
        throw new Error('denied');
      },
      clear: () => {},
    });
    expect(saved_rule()).toBeUndefined();
  });
});

describe('new_game', () => {
  it('makes the match with the saved rule', () => {
    localStorage.setItem('Majiang.rule', '{"場数":1}');
    const create = vi.fn((_rule?: unknown) => 'game');
    expect(new_game(create)).toBe('game');
    expect(create).toHaveBeenCalledExactlyOnceWith({ 場数: 1 });
  });

  it('falls back to the default rule when the saved one is refused', () => {
    localStorage.setItem('Majiang.rule', '{"場数":3}');
    const create = vi.fn((rule?: unknown) => {
      if (rule) throw new Error('場数');
      return 'game';
    });
    expect(new_game(create)).toBe('game');
    expect(create).toHaveBeenLastCalledWith(undefined);
  });
});
