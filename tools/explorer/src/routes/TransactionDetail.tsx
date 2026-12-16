import type { RouteSectionProps } from '@solidjs/router';
import type { JSX } from 'solid-js';
import { UnavailableView } from '../components/UnavailableView';
import { dataSource } from '../data/DataSource';

export function TransactionDetail(props: RouteSectionProps): JSX.Element {
  return (
    <UnavailableView
      title="explorer.transaction-detail"
      load={() => dataSource.getTransaction(props.params.id ?? '')}
    />
  );
}
