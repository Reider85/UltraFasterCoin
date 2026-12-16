import type { RouteSectionProps } from '@solidjs/router';
import type { JSX } from 'solid-js';
import { UnavailableView } from '../components/UnavailableView';
import { dataSource } from '../data/DataSource';

export function RoundDetail(props: RouteSectionProps): JSX.Element {
  return (
    <UnavailableView
      title="explorer.round-detail"
      load={() => dataSource.getRound(props.params.id ?? '')}
    />
  );
}
