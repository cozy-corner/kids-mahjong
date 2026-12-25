import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { clearSelector, setSelector } from '../src/selector';
import { keydown, keyup, press } from './fixtures/keys';

let list: HTMLElement[];
let clicked: string[];

beforeEach(() => {
  document.body.innerHTML = '<div id="a"></div><div id="b"></div><div id="c"></div>';
  list = [...document.querySelectorAll<HTMLElement>('div')];
  clicked = [];
  for (const el of list) el.addEventListener('click', () => clicked.push(el.id));
});

afterEach(() => clearSelector('test'));

const selected = () => document.activeElement?.id ?? '';

describe('setSelector', () => {
  it.each([
    [0, 'a'],
    [-1, 'c'],
    [null, ''],
  ])('selects the item at %s first', (focus, id) => {
    setSelector(list, 'test', { focus });
    expect(selected()).toBe(id);
  });

  it.each([
    ['ArrowRight', 'b', 'c'],
    ['l', 'b', 'c'],
    ['k', 'b', 'c'],
    ['ArrowLeft', 'b', 'a'],
    ['h', 'b', 'a'],
    ['j', 'b', 'a'],
  ])('moves with %s and stops at the end', (key, once, twice) => {
    setSelector(list, 'test', { focus: 1 });
    press(key);
    expect(selected()).toBe(twice);
    press(key);
    expect(selected()).toBe(twice);
    setSelector(list, 'test', { focus: key === 'ArrowRight' || key === 'l' || key === 'k' ? 0 : 2 });
    press(key);
    expect(selected()).toBe(once);
  });

  it.each([
    ['ArrowRight', 'a'],
    ['ArrowLeft', 'c'],
  ])('starts from the end when nothing is selected and %s is pressed', (key, id) => {
    setSelector(list, 'test', { focus: null });
    press(key);
    expect(selected()).toBe(id);
  });

  it('clicks the selected item once when Enter is released', () => {
    setSelector(list, 'test', { focus: 1 });
    expect(keydown('Enter').defaultPrevented).toBe(true);
    expect(keydown('Enter', { repeat: true }).defaultPrevented).toBe(true);
    expect(clicked).toEqual([]);
    keyup('Enter');
    expect(clicked).toEqual(['b']);
  });

  it('clicks the selected item once when Space is released', () => {
    setSelector(list, 'test', { focus: 1 });
    expect(keydown(' ').defaultPrevented).toBe(true);
    expect(keydown(' ', { repeat: true }).defaultPrevented).toBe(true);
    expect(clicked).toEqual([]);
    expect(keyup(' ').defaultPrevented).toBe(true);
    expect(clicked).toEqual(['b']);
  });

  it('ignores a Space that was already down when the list appeared', () => {
    keydown(' ');
    setSelector(list, 'test', { focus: 0 });
    keyup(' ');
    expect(clicked).toEqual([]);
  });

  it('ignores an Enter that was already down when the list appeared', () => {
    keydown('Enter');
    setSelector(list, 'test', { focus: 0 });
    keydown('Enter', { repeat: true });
    keyup('Enter');
    expect(clicked).toEqual([]);
  });

  it('does not click again after the browser took a modified Enter', () => {
    setSelector(list, 'test', { focus: 0 });
    keydown('Enter', { ctrlKey: true });
    keyup('Enter');
    expect(clicked).toEqual([]);
  });

  it('leaves Enter to a focused element outside the list', () => {
    setSelector([list[0], list[1]], 'test', { focus: null });
    list[2].tabIndex = 0;
    list[2].focus();
    expect(keydown('Enter').defaultPrevented).toBe(false);
  });

  it('selects the item under the mouse', () => {
    setSelector(list, 'test', { focus: 0 });
    list[2].dispatchEvent(new MouseEvent('mouseenter'));
    expect(selected()).toBe('c');
    list[2].dispatchEvent(new MouseEvent('mouseleave'));
    expect(selected()).toBe('');
  });

  it.each(['ctrlKey', 'metaKey', 'altKey'])('leaves keys with %s to the browser', (modifier) => {
    setSelector(list, 'test', { focus: 0 });
    expect(press('l', { [modifier]: true }).defaultPrevented).toBe(false);
    press('Enter', { [modifier]: true });
    expect(selected()).toBe('a');
    expect(clicked).toEqual([]);
  });

  it('does not let the Enter that chose an item choose again in the next list', () => {
    setSelector([list[0]], 'test', { focus: 0 });
    list[0].addEventListener('click', () => setSelector([list[1]], 'test', { focus: 0 }));
    press('Enter');
    expect(clicked).toEqual(['a']);
  });

  it('ignores every key after clearSelector', () => {
    setSelector(list, 'test', { focus: 1 });
    clearSelector('test');
    expect(selected()).toBe('');
    expect(list[1].getAttribute('tabindex')).toBeNull();
    for (const key of ['ArrowLeft', 'ArrowRight', 'h', 'j', 'k', 'l', 'Enter', ' ']) {
      expect(press(key).defaultPrevented).toBe(false);
    }
    expect(selected()).toBe('');
    expect(clicked).toEqual([]);
  });
});
