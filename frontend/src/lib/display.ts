const number = new Intl.NumberFormat('en-US', { maximumFractionDigits: 4 });
const date = new Intl.DateTimeFormat('en-US', {
  month: 'short', day: '2-digit', year: 'numeric', hour: '2-digit', minute: '2-digit',
  second: '2-digit', timeZone: 'UTC', hour12: true
});

export const fmt = (value: number | null | undefined) => value == null ? '—' : number.format(value);
export const amount = (value: number | null | undefined, symbol: string) =>
  value == null ? '—' : fmt(value) + ' ' + symbol;
export function utc(value: string | null) {
  if (!value) return '—';
  const parts = Object.fromEntries(date.formatToParts(new Date(value)).map(p => [p.type, p.value]));
  return `${parts.month}-${parts.day}-${parts.year} ${parts.hour}:${parts.minute}:${parts.second} ${parts.dayPeriod}`;
}
export const pct = (value: number | null) => value == null ? '—' : value.toFixed(2) + '%';
export const shortKey = (value: string) => value.slice(0, 10) + '…' + value.slice(-8);
export const statusText = (value: string) => value.replaceAll('_', ' ');
export const stateColor = (value: string) => value === 'proposed' || value === 'active_ongoing' ? 'positive' : /skipped|slashed/.test(value) ? 'negative' : 'neutral';
