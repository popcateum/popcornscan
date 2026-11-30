import { json } from '@sveltejs/kit';
import type { RequestHandler } from './$types';
import { api } from '$lib/server/api';
import type { SearchMatch } from '$lib/types';

export const GET: RequestHandler = async ({ fetch, url }) => {
  const q = url.searchParams.get('q')?.trim();
  if (!q || q.length > 100) return json({ results: [] });
  const matches = await api<{ results: SearchMatch[] }>(fetch, 'search', new URLSearchParams({ q }));
  return json(matches, { headers: { 'cache-control': 'no-store' } });
};
