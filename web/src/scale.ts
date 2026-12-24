// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang

export function scale(board: HTMLElement, space: HTMLElement): void {
  const dh = document.body.clientHeight;
  const bh = board.offsetHeight;
  if (bh >= dh && space.offsetHeight > 0) {
    const margin = (dh - bh) / 2;
    board.style.transform = `translate(0px, ${margin}px) scale(${dh / bh})`;
    window.scrollTo(0, space.offsetHeight);
  } else {
    board.style.transform = '';
  }
}
