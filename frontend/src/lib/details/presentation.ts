export type DepositRecord = {
  slot: number;
  epoch: number;
  timestamp: string;
  position: number;
  kind: 'beacon' | 'request';
  pubkey: string;
  withdrawal_credentials: string;
  amount: number;
  request_index: number | null;
  validator_index: number | null;
};

const precise = new Intl.NumberFormat('en-US', { maximumFractionDigits: 9 });
const utcTime = new Intl.DateTimeFormat('en-US', {
  month: 'short',
  day: '2-digit',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  second: '2-digit',
  hour12: true,
  timeZone: 'UTC'
});

export const coins = (n: number | null | undefined, ticker: string) =>
  n == null ? '—' : precise.format(n) + ' ' + ticker;

export function dateUTC(iso: string) {
  const parts = Object.fromEntries(utcTime.formatToParts(new Date(iso)).map((p) => [p.type, p.value]));
  return `${parts.month}-${parts.day}-${parts.year} ${parts.hour}:${parts.minute}:${parts.second} ${parts.dayPeriod} +UTC`;
}
