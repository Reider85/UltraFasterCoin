import { Show, type JSX } from 'solid-js';
import { t, type Key } from '../i18n';
import { locale } from '../state';

export type StateKind = 'loading' | 'error' | 'empty' | 'unavailable';

interface Props {
  kind: StateKind;
  detail?: Key;
  onRetry?: () => void;
}

const MESSAGE_KEY: Record<StateKind, Key> = {
  loading: 'common.loading',
  error: 'common.error',
  empty: 'common.empty',
  unavailable: 'common.unavailable',
};

export function StateView(props: Props): JSX.Element {
  return (
    <div
      class={`state-view state-${props.kind}`}
      role={props.kind === 'error' ? 'alert' : 'status'}
    >
      <p class="state-message">
        <strong>{t(locale(), MESSAGE_KEY[props.kind])}</strong>
        <Show when={props.detail}>{(key) => <span> · {t(locale(), key())}</span>}</Show>
      </p>
      <Show when={props.onRetry} keyed>
        {(retry) => (
          <button type="button" class="state-retry" onClick={() => retry()}>
            {t(locale(), 'common.retry')}
          </button>
        )}
      </Show>
    </div>
  );
}
