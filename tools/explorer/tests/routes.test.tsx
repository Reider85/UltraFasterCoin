import { render } from 'solid-js/web';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { App } from '../src/App';
import { t, type Key } from '../src/i18n';
import { setLocale } from '../src/state';

const ROUTES: ReadonlyArray<{ path: string; title: Key }> = [
  { path: '/', title: 'explorer.rounds' },
  { path: '/certs', title: 'explorer.certificates' },
  { path: '/batches', title: 'explorer.batches' },
  { path: '/round/1', title: 'explorer.round-detail' },
  { path: '/tx/abc', title: 'explorer.transaction-detail' },
];

let dispose: (() => void) | undefined;
let host: HTMLDivElement | undefined;

beforeEach(() => {
  setLocale('en');
});

afterEach(() => {
  dispose?.();
  dispose = undefined;
  host?.remove();
  host = undefined;
});

describe('explorer routes (UFC-177)', () => {
  for (const route of ROUTES) {
    it(`${route.path} renders semantic markup and an honest unavailable state`, async () => {
      window.history.pushState({}, '', route.path);
      host = document.createElement('div');
      document.body.append(host);
      dispose = render(() => <App />, host);
      await new Promise((resolve) => setTimeout(resolve, 0));

      expect(host.querySelector('header')).not.toBeNull();
      expect(host.querySelector('nav')).not.toBeNull();
      expect(host.querySelector('main')).not.toBeNull();

      const heading = host.querySelector('h1');
      expect(heading?.textContent).toBe(t('en', route.title));

      const status = host.querySelector('[role="status"]');
      expect(status?.textContent).toContain(t('en', 'common.unavailable'));
      expect(status?.textContent).toContain(t('en', 'common.stage-note'));
      expect(host.textContent).not.toMatch(/\b[0-9]{4,}\b/);
    });
  }

  it('switches locale from the generated dictionaries', async () => {
    window.history.pushState({}, '', '/');
    host = document.createElement('div');
    document.body.append(host);
    dispose = render(() => <App />, host);
    await new Promise((resolve) => setTimeout(resolve, 0));

    setLocale('ru');
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(document.documentElement.lang).toBe('ru');
    expect(host.querySelector('h1')?.textContent).toBe(t('ru', 'explorer.rounds'));
  });
});
