import { beforeEach, describe, expect, it } from 'vitest';
import html from '../index.html?raw';
import { GameCtl } from '../src/gamectl';
import { setLang } from '../src/i18n';
import { mount } from './fixtures/boards';

beforeEach(() => {
  setLang('ja');
  localStorage.clear();
  mount(html);
});

const $ = (selector: string) => document.querySelector<HTMLElement>(selector)!;
const dots = () => document.querySelectorAll('.speed span:not(.off)').length;
const make = () => new GameCtl($('.controller'), 'Majiang.pref');

describe('GameCtl', () => {
  it.each([
    ['{"speed":99}', 5],
    ['{"speed":2.5}', 2],
    ['{"speed":"fast"}', 3],
    ['{}', 3],
  ])('brings the stored %s into range', (stored, speed) => {
    localStorage.setItem('Majiang.pref', stored);
    expect(make().speed).toBe(speed);
  });

  it('starts at speed 3 and keeps the chosen speed within 1 to 5', () => {
    const ctl = make();
    expect(ctl.speed).toBe(3);
    expect(dots()).toBe(3);
    for (let i = 0; i < 4; i++) $('.speed .plus').click();
    expect(ctl.speed).toBe(5);
    expect(dots()).toBe(5);
    for (let i = 0; i < 6; i++) $('.speed .minus').click();
    expect(ctl.speed).toBe(1);
    expect(make().speed).toBe(1);
  });
});
