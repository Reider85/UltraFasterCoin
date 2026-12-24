import { createSignal, onMount, type JSX } from 'solid-js';
import type { DataSourceResult } from '../data/DataSource';
import { t, type Key } from '../i18n';
import { locale } from '../state';
import { StateView } from './StateView';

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
      <StateView
        kind={loaded() ? 'unavailable' : 'loading'}
        detail={loaded() ? 'common.stage-note' : undefined}
      />
    </section>
  );
}
