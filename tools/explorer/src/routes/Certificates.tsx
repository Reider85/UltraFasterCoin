import type { JSX } from 'solid-js';
import { UnavailableView } from '../components/UnavailableView';
import { dataSource } from '../data/DataSource';

export function Certificates(): JSX.Element {
  return <UnavailableView title="explorer.certificates" load={dataSource.getCertificates} />;
}
