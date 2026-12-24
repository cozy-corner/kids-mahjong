import { afterEach, describe, expect, it, vi } from 'vitest';
import { scale } from '../src/scale';

function element(height: number): HTMLElement {
  const el = document.createElement('div');
  Object.defineProperty(el, 'offsetHeight', { value: height });
  return el;
}

function fit(screen: number, board: number) {
  Object.defineProperty(document.body, 'clientHeight', { value: screen, configurable: true });
  const el = element(board);
  scale(el, element(100));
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

  it('leaves a shorter board alone', () => {
    const scrollTo = vi.spyOn(window, 'scrollTo');
    expect(fit(800, 680)).toBe('');
    expect(scrollTo).not.toHaveBeenCalled();
  });
});
