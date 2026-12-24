import { describe, expect, it } from 'vitest';
import { formatDate, formatNumber } from '../src/format';

describe('locale-aware formatting (UFC-182)', () => {
  it('groups numbers via Intl for en/ru/zh', () => {
    expect(formatNumber(1234567, 'en')).toBe('1,234,567');
    expect(formatNumber(1234567, 'zh')).toBe('1,234,567');
    expect(formatNumber(1234567, 'ru')).toBe('1\u00A0234\u00A0567');
    expect(formatNumber(0n, 'en')).toBe('0');
  });

  it('formats dates via Intl in UTC for en/ru/zh', () => {
    expect(formatDate(0, 'en')).toBe('01/01/1970');
    expect(formatDate(0, 'ru')).toBe('01.01.1970');
    expect(formatDate(0, 'zh')).toContain('1970');
  });
});
