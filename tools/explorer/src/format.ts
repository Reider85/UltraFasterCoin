import type { Locale } from './i18n';
import { locale } from './state';

export function formatNumber(value: number | bigint, loc: Locale = locale()): string {
  return new Intl.NumberFormat(loc).format(value);
}

export function formatDate(unixSeconds: number, loc: Locale = locale()): string {
  return new Intl.DateTimeFormat(loc, {
    timeZone: 'UTC',
    year: 'numeric',
    month: '2-digit',
    day: '2-digit',
  }).format(new Date(unixSeconds * 1000));
}
