import { describe, expect, it } from 'vitest';
import { dataSource, type DataSourceResult } from '../src/data/DataSource';

const calls: ReadonlyArray<{
  feature: string;
  call: () => Promise<DataSourceResult<never>>;
}> = [
  { feature: 'explorer.rounds', call: () => dataSource.getRounds() },
  { feature: 'explorer.round-detail', call: () => dataSource.getRound('1') },
  { feature: 'explorer.certificates', call: () => dataSource.getCertificates() },
  { feature: 'explorer.batches', call: () => dataSource.getBatches() },
  { feature: 'explorer.transaction-detail', call: () => dataSource.getTransaction('abc') },
];

describe('DataSource typed stubs (invariant #29)', () => {
  for (const { feature, call } of calls) {
    it(`${feature} returns a typed NotImplemented error`, async () => {
      const result = await call();
      expect(result.ok).toBe(false);
      if (!result.ok) {
        expect(result.error.code).toBe('NotImplemented');
        expect(result.error.feature).toBe(feature);
        expect(result.error.issue).toBe('UFC-177');
      }
    });
  }
});
