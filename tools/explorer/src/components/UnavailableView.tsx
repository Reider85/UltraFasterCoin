import { createSignal, onMount, type JSX } from 'solid-js';
import type { DataSourceResult } from '../data/DataSource';
import { t, type Key } from '../i18n';
import { locale } from '../state';

interface Props {
  title: Key;
  load: () => Promise<DataSourceResult<never>>;
}

export function UnavailableView(props: Props): JSX.Element {
  const [loaded, setLoaded] = createSignal(false);

  onMount(() => {
    void props.load().then(() => setLoaded(true));
  });

  return (
    <section class="view">
      <h1>{t(locale(), props.title)}</h1>
      {loaded() ? (
        <p class="unavailable" role="status">
          {t(locale(), 'common.unavailable')} · {t(locale(), 'common.stage-note')}
        </p>
      ) : (
        <p role="status">{t(locale(), 'common.loading')}</p>
      )}
    </section>
  );
}
