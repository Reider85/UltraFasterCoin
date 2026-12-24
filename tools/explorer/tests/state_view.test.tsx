import { render } from 'solid-js/web';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { StateView } from '../src/components/StateView';
import { t } from '../src/i18n';
import { setLocale } from '../src/state';

let dispose: (() => void) | undefined;
let host: HTMLDivElement | undefined;

function mount(node: () => ReturnType<typeof StateView>): HTMLDivElement {
  host = document.createElement('div');
  document.body.append(host);
  dispose = render(node, host);
  return host;
}

afterEach(() => {
  dispose?.();
  dispose = undefined;
  host?.remove();
  host = undefined;
  setLocale('en');
});

describe('unified state components (UFC-182)', () => {
  it('renders loading, empty and unavailable as status with i18n messages', () => {
    const kinds = [
      { kind: 'loading' as const, key: 'common.loading' as const },
      { kind: 'empty' as const, key: 'common.empty' as const },
      { kind: 'unavailable' as const, key: 'common.unavailable' as const },
    ];
    for (const item of kinds) {
      const root = mount(() => (
        <StateView kind={item.kind} detail={item.kind === 'unavailable' ? 'common.stage-note' : undefined} />
      ));
      const status = root.querySelector('[role="status"]');
      expect(status?.textContent).toContain(t('en', item.key));
      if (item.kind === 'unavailable') {
        expect(status?.textContent).toContain(t('en', 'common.stage-note'));
      }
      dispose?.();
      dispose = undefined;
      host?.remove();
      host = undefined;
    }
  });

  it('renders typed error with retry only when a retry action is provided', () => {
    const retry = vi.fn();
    const root = mount(() => (
      <StateView kind="error" detail="common.error" onRetry={retry} />
    ));
    const alert = root.querySelector('[role="alert"]');
    expect(alert?.textContent).toContain(t('en', 'common.error'));
    const button = root.querySelector<HTMLButtonElement>('button.state-retry');
    expect(button?.textContent).toBe(t('en', 'common.retry'));
    button?.click();
    expect(retry).toHaveBeenCalledTimes(1);
  });

  it('localizes state messages across en/ru/zh', () => {
    setLocale('ru');
    const root = mount(() => <StateView kind="unavailable" detail="common.stage-note" />);
    expect(root.querySelector('[role="status"]')?.textContent).toContain(t('ru', 'common.unavailable'));
    expect(root.querySelector('[role="status"]')?.textContent).toContain(t('ru', 'common.stage-note'));
    setLocale('zh');
    expect(root.querySelector('[role="status"]')?.textContent).toContain(t('zh', 'common.unavailable'));
  });
});
