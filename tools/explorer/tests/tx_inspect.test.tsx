import { render } from 'solid-js/web';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import txBuilder from '../../../crates/ufc-ui/tests/golden/tx_builder.json';
import { App } from '../src/App';
import { t } from '../src/i18n';
import { setLocale } from '../src/state';

let dispose: (() => void) | undefined;
let host: HTMLDivElement | undefined;

async function renderRoute(path: string): Promise<HTMLDivElement> {
  window.history.pushState({}, '', path);
  host = document.createElement('div');
  document.body.append(host);
  dispose = render(() => <App />, host);
  await new Promise((resolve) => setTimeout(resolve, 0));
  return host;
}

async function submitHex(hex: string): Promise<void> {
  const textarea = host?.querySelector<HTMLTextAreaElement>('#inspect-canonical-hex');
  const form = host?.querySelector<HTMLFormElement>('form.inspect-form');
  expect(textarea).not.toBeNull();
  expect(form).not.toBeNull();
  if (!textarea || !form) return;
  textarea.value = hex;
  textarea.dispatchEvent(new Event('input', { bubbles: true }));
  form.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }));
  await new Promise((resolve) => setTimeout(resolve, 0));
}

beforeEach(() => {
  setLocale('en');
});

afterEach(() => {
  dispose?.();
  dispose = undefined;
  host?.remove();
  host = undefined;
});

describe('web-SPA tx-inspector (UFC-181)', () => {
  it('renders semantic markup and a hex input without invented fields', async () => {
    const root = await renderRoute('/tx/inspect');

    expect(root.querySelector('header')).not.toBeNull();
    expect(root.querySelector('nav')).not.toBeNull();
    expect(root.querySelector('main')).not.toBeNull();
    expect(root.querySelector('h1')?.textContent).toBe(t('en', 'inspect.title'));
    expect(root.querySelector('#inspect-canonical-hex')).not.toBeNull();
    expect(root.querySelector('.inspect-fields')).toBeNull();
    expect(root.querySelector('[role="alert"]')).toBeNull();
    expect(root.querySelector('nav a[href="/tx/inspect"]')?.textContent).toBe(t('en', 'inspect.nav'));
  });

  it('decodes a golden canonical transaction and reports unavailable signature verification', async () => {
    const root = await renderRoute('/tx/inspect');
    await submitHex(txBuilder.canonical_hex);

    expect(root.querySelector('[role="alert"]')).toBeNull();
    const fields = root.querySelector('.inspect-fields');
    expect(fields).not.toBeNull();
    expect(fields?.textContent).toContain(txBuilder.txid_hex);
    expect(fields?.textContent).toContain(t('en', 'inspect.type-transfer'));
    expect(fields?.textContent).toContain(t('en', 'common.unavailable'));
    expect(fields?.textContent).toContain(t('en', 'inspect.signature-stage-note'));
  });

  it('shows a typed error and no partial fields on broken input', async () => {
    const root = await renderRoute('/tx/inspect');
    await submitHex('zz');

    const alert = root.querySelector('[role="alert"]');
    expect(alert?.textContent).toBe(t('en', 'inspect.error-invalid-hex'));
    expect(root.querySelector('.inspect-fields')).toBeNull();
  });

  it('localizes the inspector heading from generated dictionaries', async () => {
    const root = await renderRoute('/tx/inspect');
    setLocale('ru');
    await new Promise((resolve) => setTimeout(resolve, 0));

    expect(root.querySelector('h1')?.textContent).toBe(t('ru', 'inspect.title'));
    expect(document.documentElement.lang).toBe('ru');
  });
});
