import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';

const source = (name: string): string =>
  readFileSync(join(process.cwd(), 'src', name), 'utf8');

const css = source('styles.css');
const components = [
  'App.tsx',
  'format.ts',
  'index.tsx',
  'components/Controls.tsx',
  'components/Nav.tsx',
  'components/StateView.tsx',
  'components/UnavailableView.tsx',
  'routes/Batches.tsx',
  'routes/Certificates.tsx',
  'routes/Home.tsx',
  'routes/RoundDetail.tsx',
  'routes/TransactionDetail.tsx',
  'routes/TxInspect.tsx',
  'data/txCodec.ts',
].map(source);
const sources = [...components, css].join('\n');

describe('design system boundaries (UFC-174/175)', () => {
  it('imports the generated tokens.css', () => {
    expect(css).toContain("url('../../../crates/ufc-ui/web/tokens.css')");
  });

  it('has no hardcoded colors', () => {
    expect(sources).not.toMatch(/#[0-9a-fA-F]{3,8}\b/);
    expect(sources).not.toMatch(/\brgba?\(/);
  });

  it('has no hardcoded English UI strings outside i18n', () => {
    expect(sources).not.toMatch(/>\s*(Unavailable|Loading|Rounds|Batches|Certificates|Settings|Language|Theme)\s*</);
    expect(sources).not.toMatch(/aria-label="[A-Za-z]/);
  });
});
