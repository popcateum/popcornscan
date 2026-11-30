import type { PageServerLoad } from './$types';
import { api } from '$lib/server/api';
import type { SearchMatch } from '$lib/types';

export const load: PageServerLoad = async ({ url, fetch }) => {
  const q = url.searchParams.get('q')?.trim() ?? '';
  if (!q || q.length > 100) return { q, results: [] as SearchMatch[] };
  const { results } = await api<{results: SearchMatch[]}>(fetch, 'search', new URLSearchParams({ q }));
  return { q, results };
};
