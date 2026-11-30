import { env } from '$env/dynamic/private';
import { error } from '@sveltejs/kit';

export function apiUrl(path: string) {
  return new URL('/api/' + path, env.API_BASE_URL || 'http://127.0.0.1:8082');
}

export async function api<T>(fetcher: typeof fetch, path: string, query?: URLSearchParams): Promise<T> {
  const url = apiUrl(path);
  if (query) url.search = query.toString();
  let response: Response;
  try {
    response = await fetcher(url, { signal: AbortSignal.timeout(8000) });
  } catch {
    error(503, 'The explorer API is unavailable. Please try again shortly.');
  }
  if (response.status === 404) error(404, 'This record is not in the indexed data.');
  if (response.status === 400) error(400, 'The explorer could not read these search or filter parameters.');
  if (!response.ok) error(503, 'The explorer API is unavailable. Please try again shortly.');
  return await response.json() as T;
}
