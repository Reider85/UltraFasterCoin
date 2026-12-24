import { A } from '@solidjs/router';
import { For, type JSX } from 'solid-js';
import { t, type Key } from '../i18n';
import { locale } from '../state';

const LINKS: ReadonlyArray<{ href: string; label: Key }> = [
  { href: '/', label: 'explorer.rounds' },
  { href: '/certs', label: 'explorer.certificates' },
  { href: '/batches', label: 'explorer.batches' },
  { href: '/tx/inspect', label: 'inspect.nav' },
];

export function Nav(): JSX.Element {
  return (
    <nav aria-label={t(locale(), 'explorer.title')}>
      <ul class="nav-list">
        <For each={LINKS}>
          {(link) => (
            <li>
              <A href={link.href}>{t(locale(), link.label)}</A>
            </li>
          )}
        </For>
      </ul>
    </nav>
  );
}
