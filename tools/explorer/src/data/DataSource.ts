export interface NotImplementedError {
  code: 'NotImplemented';
  feature: string;
  issue: string;
}

export type DataSourceResult<T> =
  | { ok: true; value: T }
  | { ok: false; error: NotImplementedError };

export interface DataSource {
  getRounds(): Promise<DataSourceResult<never>>;
  getRound(id: string): Promise<DataSourceResult<never>>;
  getCertificates(): Promise<DataSourceResult<never>>;
  getBatches(): Promise<DataSourceResult<never>>;
  getTransaction(id: string): Promise<DataSourceResult<never>>;
}

function notImplemented(feature: string): DataSourceResult<never> {
  return { ok: false, error: { code: 'NotImplemented', feature, issue: 'UFC-177' } };
}

export const dataSource: DataSource = {
  getRounds: async () => notImplemented('explorer.rounds'),
  getRound: async () => notImplemented('explorer.round-detail'),
  getCertificates: async () => notImplemented('explorer.certificates'),
  getBatches: async () => notImplemented('explorer.batches'),
  getTransaction: async () => notImplemented('explorer.transaction-detail'),
};
