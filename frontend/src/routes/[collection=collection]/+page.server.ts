import type { PageServerLoad } from './$types';
import type { Block, Epoch, Validator, PageResult, ValidatorCounts } from '$lib/types';
import { api } from '$lib/server/api';
import { error } from '@sveltejs/kit';

export const load: PageServerLoad = async ({ params, url, fetch }) => {
  const filters = new URLSearchParams();
  for (const key of ['page', 'limit', 'status', 'epoch', 'proposer', 'q', 'order', 'sort']) {
    const value = url.searchParams.get(key)?.trim();
    if (value) filters.set(key, value);
  }
  const limit = Number(filters.get('limit') || 10);
  const page = Number(filters.get('page') || 1);
  if (!Number.isSafeInteger(page) || page < 1 || !Number.isInteger(limit) || limit < 1 || limit > 100) {
    error(400, 'Choose a positive page number and a page size between 1 and 100.');
  }
  filters.set('limit', String(limit));
  const common = {
    status: filters.get('status') || '',
    epoch: filters.get('epoch'),
    proposer: filters.get('proposer'),
    asOf: new Date().toISOString(),
  };
  switch (params.collection) {
    case 'blocks':
      return {
        ...common,
        kind: 'blocks' as const,
        result: await api<PageResult<Block>>(fetch, 'blocks', filters),
      };
    case 'epochs':
      return {
        ...common,
        kind: 'epochs' as const,
        result: await api<PageResult<Epoch>>(fetch, 'epochs', filters),
      };
    default:
      if (params.collection === 'leaderboard') {
        filters.set('sort', 'balance');
        filters.set('order', 'desc');
      } else filters.set('counts', '1');
      return {
        ...common,
        kind: params.collection,
        result: await api<PageResult<Validator> & { counts?: ValidatorCounts }>(fetch, 'validators', filters),
      };
  }
};
