import type { JSX } from 'solid-js';
import { UnavailableView } from '../components/UnavailableView';
import { dataSource } from '../data/DataSource';

export function Batches(): JSX.Element {
  return <UnavailableView title="explorer.batches" load={dataSource.getBatches} />;
}
