import type { PageServerLoad } from './$types';
import { api } from '$lib/server/api';
import type { Overview } from '$lib/types';

export const load: PageServerLoad = async ({ fetch, setHeaders }) => {
  setHeaders({ 'cache-control': 'no-store' });
  try {
    return { overview: await api<Overview>(fetch, 'overview'), error: null };
  } catch {
    return { overview: null, error: 'The explorer API is unavailable. Please try again shortly.' };
  }
};
