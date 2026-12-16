import type { JSX } from 'solid-js';
import { UnavailableView } from '../components/UnavailableView';
import { dataSource } from '../data/DataSource';

export function Home(): JSX.Element {
  return <UnavailableView title="explorer.rounds" load={dataSource.getRounds} />;
}
