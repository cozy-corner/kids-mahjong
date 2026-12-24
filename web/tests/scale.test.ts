import { afterEach, describe, expect, it, vi } from 'vitest';
import { scale } from '../src/scale';

function element(height: number): HTMLElement {
  const el = document.createElement('div');
  Object.defineProperty(el, 'offsetHeight', { value: height });
  return el;
}

function fit(screen: number, board: number, space = 100) {
  Object.defineProperty(document.body, 'clientHeight', { value: screen, configurable: true });
  const el = element(board);
  scale(el, element(space));
  return el.style.transform;
}

describe('scale', () => {
  afterEach(() => vi.restoreAllMocks());

  it('shrinks a taller board and scrolls past the space above it', () => {
    const scrollTo = vi.spyOn(window, 'scrollTo');
    expect(fit(340, 680)).toBe('translate(0px, -170px) scale(0.5)');
    expect(scrollTo).toHaveBeenCalledWith(0, 100);
  });

  it('scrolls past the space when the board is exactly as tall as the screen', () => {
    const scrollTo = vi.spyOn(window, 'scrollTo');
    fit(450, 450);
    expect(scrollTo).toHaveBeenCalledWith(0, 100);
  });

  it('leaves the board alone when there is no space above it', () => {
    const scrollTo = vi.spyOn(window, 'scrollTo');
    // 高い画面では body の高さが盤の高さになる
    expect(fit(680, 680, 0)).toBe('');
    expect(scrollTo).not.toHaveBeenCalled();
  });
});
