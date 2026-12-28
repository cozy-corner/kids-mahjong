// Copyright (c) 2017, 2021 Satoshi Kobayashi. MIT License: web/LICENSE-majiang
import { CPUS } from './cpus';
import type * as wire from './generated/mahjong_wasm';
import { cpu_en } from './i18n/cpu_en';
import { STORAGE, saved_cpus } from './saved_cpus';

let listeners: AbortController | undefined;

export function setup(root: HTMLElement): void {
  listeners?.abort();
  listeners = new AbortController();
  const { signal } = listeners;

  const lang = document.documentElement.lang === 'en' ? 'en' : 'ja';
  for (const el of document.querySelectorAll<HTMLElement>('[data-i18n]')) {
    el.textContent = lang === 'en' ? cpu_en[el.dataset.i18n!] : el.dataset.i18n!;
  }
  if (lang === 'en') document.title = cpu_en['CPUの設定'];

  const form = root.querySelector<HTMLFormElement>('form')!;
  const message = root.querySelector<HTMLElement>('.message')!;
  const selects = [...form.querySelectorAll('select')];
  const saved = saved_cpus();
  let unsaved = false;

  for (const select of selects) {
    for (const [cpu, text] of Object.entries(CPUS)) {
      const option = document.createElement('option');
      option.value = cpu;
      option.textContent = text[lang].name;
      select.append(option);
    }
    select.value = saved[select.name as keyof wire.Cpus];
    const describe = () => {
      select.parentElement!.querySelector('.description')!.textContent = CPUS[select.value as wire.Cpu][lang].description;
    };
    describe();
    select.addEventListener(
      'change',
      () => {
        unsaved = true;
        describe();
      },
      { signal },
    );
  }

  let timer: ReturnType<typeof setTimeout> | undefined;
  form.addEventListener(
    'submit',
    (ev) => {
      ev.preventDefault();
      try {
        localStorage.setItem(STORAGE, JSON.stringify(Object.fromEntries(selects.map((el) => [el.name, el.value]))));
      } catch {
        return;
      }
      unsaved = false;
      message.classList.remove('hide');
      message.scrollIntoView?.({ block: 'nearest' });
      clearTimeout(timer);
      timer = setTimeout(() => message.classList.add('hide'), 2000);
    },
    { signal },
  );
  message.addEventListener('click', () => message.classList.add('hide'), { signal });

  window.addEventListener(
    'beforeunload',
    (ev) => {
      if (unsaved) ev.preventDefault();
    },
    { signal },
  );
}
