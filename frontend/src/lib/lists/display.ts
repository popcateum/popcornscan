import { utc } from '$lib/display';

export function age(timestamp: string, anchor: string) {
  const seconds = Math.max(0, Math.floor((Date.parse(anchor) - Date.parse(timestamp)) / 1000));
  if (!Number.isFinite(seconds)) return utc(timestamp);
  if (seconds < 2) return 'just now';
  if (seconds < 60) return seconds + ' secs ago';
  const minutes = Math.floor(seconds / 60);
  if (minutes < 60) return minutes + (minutes === 1 ? ' min ago' : ' mins ago');
  const hours = Math.floor(minutes / 60);
  if (hours < 24) return hours + (hours === 1 ? ' hr ago' : ' hrs ago');
  const days = Math.floor(hours / 24);
  return days + (days === 1 ? ' day ago' : ' days ago');
}

export function listHref(base: URL, changes: Record<string, string | number | null>) {
  const url = new URL(base);
  for (const [key, value] of Object.entries(changes)) {
    if (value == null || value === '' || (key === 'page' && Number(value) === 1))
      url.searchParams.delete(key);
    else url.searchParams.set(key, String(value));
  }
  return url.pathname + url.search;
}
