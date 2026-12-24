import { createSignal, For, Show, type JSX } from 'solid-js';
import {
  bytesToHex,
  decodeCanonicalHex,
  hexToBytes,
  verifySignatureInWeb,
  type CodecError,
  type DecodedTransaction,
} from '../data/txCodec';
import { StateView } from '../components/StateView';
import { formatNumber } from '../format';
import { t } from '../i18n';
import { locale } from '../state';

type InspectState =
  | { kind: 'idle' }
  | { kind: 'error'; error: CodecError }
  | { kind: 'ok'; tx: DecodedTransaction };

function displayFieldValue(value: string): string {
  return /^\d+$/.test(value) ? formatNumber(BigInt(value)) : value;
}

export function TxInspect(): JSX.Element {
  const [input, setInput] = createSignal('');
  const [state, setState] = createSignal<InspectState>({ kind: 'idle' });

  const inspect = () => {
    const result = decodeCanonicalHex(input());
    setState(result.ok ? { kind: 'ok', tx: result.value } : { kind: 'error', error: result.error });
  };

  const onFile = async (event: Event) => {
    const field = event.currentTarget as HTMLInputElement;
    const file = field.files?.[0];
    if (!file) return;
    try {
      const result = hexToBytes(await file.text());
      if (!result.ok) {
        setState({ kind: 'error', error: result.error });
        return;
      }
      setInput(bytesToHex(result.value));
      inspect();
    } catch {
      setState({
        kind: 'error',
        error: { code: 'FileError', field: 'file', messageKey: 'inspect.error-file' },
      });
    } finally {
      field.value = '';
    }
  };

  const clear = () => {
    setInput('');
    setState({ kind: 'idle' });
  };

  const onSubmit = (event: Event) => {
    event.preventDefault();
    inspect();
  };

  return (
    <section class="view">
      <h1>{t(locale(), 'inspect.title')}</h1>
      <form class="inspect-form" onSubmit={onSubmit} noValidate>
        <div class="inspect-field">
          <label for="inspect-canonical-hex">{t(locale(), 'inspect.input-label')}</label>
          <textarea
            id="inspect-canonical-hex"
            class="inspect-input"
            rows="5"
            spellcheck={false}
            value={input()}
            onInput={(event) => setInput(event.currentTarget.value)}
          />
        </div>
        <div class="inspect-actions">
          <button type="submit">{t(locale(), 'inspect.submit')}</button>
          <label class="inspect-file">
            <span>{t(locale(), 'inspect.load-file')}</span>
            <input type="file" accept=".hex,.txt,application/octet-stream" onChange={onFile} />
          </label>
          <button type="button" onClick={clear}>
            {t(locale(), 'inspect.clear')}
          </button>
        </div>
      </form>

      <Show when={state().kind === 'idle'}>
        <StateView kind="empty" detail="inspect.input-label" />
      </Show>

      <Show
        when={state().kind === 'error' ? (state() as Extract<InspectState, { kind: 'error' }>) : undefined}
        keyed
      >
        {(err) => (
          <p class="inspect-error" role="alert">
            {t(locale(), err.error.messageKey)}
          </p>
        )}
      </Show>

      <Show
        when={state().kind === 'ok' ? (state() as Extract<InspectState, { kind: 'ok' }>) : undefined}
        keyed
      >
        {(ok) => {
          const signatureCheck = verifySignatureInWeb();
          return (
            <div class="inspect-result">
              <h2>{t(locale(), 'inspect.result')}</h2>
              <dl class="inspect-fields">
                <dt>{t(locale(), 'inspect.txid')}</dt>
                <dd class="inspect-mono">{ok.tx.txidHex}</dd>
                <dt>{t(locale(), 'inspect.format-version')}</dt>
                <dd>{formatNumber(ok.tx.formatVersion)}</dd>
                <dt>{t(locale(), 'inspect.chain-id')}</dt>
                <dd>{formatNumber(ok.tx.chainId)}</dd>
                <dt>{t(locale(), 'inspect.tx-type')}</dt>
                <dd>
                  {t(locale(), ok.tx.payloadTypeKey)} ({ok.tx.txType})
                </dd>
                <dt>{t(locale(), 'inspect.nonce')}</dt>
                <dd>{formatNumber(ok.tx.nonce)}</dd>
                <dt>{t(locale(), 'inspect.sender-pubkey')}</dt>
                <dd class="inspect-mono">{bytesToHex(ok.tx.senderPubkey)}</dd>
                <For each={ok.tx.payloadFields}>
                  {(field) => (
                    <>
                      <dt>{t(locale(), field.labelKey)}</dt>
                      <dd class="inspect-mono">{displayFieldValue(field.value)}</dd>
                    </>
                  )}
                </For>
                <dt>{t(locale(), 'inspect.signature')}</dt>
                <dd class="inspect-mono">{bytesToHex(ok.tx.signature)}</dd>
                <dt>{t(locale(), 'inspect.signature-status')}</dt>
                <dd>
                  <Show when={!signatureCheck.ok} fallback={t(locale(), 'common.ok')}>
                    <p class="unavailable" role="status">
                      {t(locale(), 'common.unavailable')} · {t(locale(), 'inspect.signature-stage-note')}
                    </p>
                  </Show>
                </dd>
              </dl>
            </div>
          );
        }}
      </Show>
    </section>
  );
}
