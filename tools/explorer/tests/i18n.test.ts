import { describe, expect, it } from 'vitest';
import { keysOf, LOCALES, t, type Key } from '../src/i18n';

describe('i18n parity (UFC-175)', () => {
  const reference = keysOf('en');

  for (const locale of LOCALES) {
    it(`${locale} has exactly the en key set`, () => {
      expect(keysOf(locale)).toEqual(reference);
    });

    it(`${locale} has a non-empty honest unavailable marker`, () => {
      expect(t(locale, 'common.unavailable' as Key)).not.toBe('');
      expect(t(locale, 'common.stage-note')).not.toBe('');
    });
  }
});
