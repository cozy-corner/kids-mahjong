import './i18n';
import { loadPai } from './pai';
import { setup } from './rule';

setup(document.body);

const pai = await loadPai();
for (const el of document.querySelectorAll<HTMLElement>('[data-pai]')) el.append(pai(el.dataset.pai!));
