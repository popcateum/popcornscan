import { api } from '$lib/server/api';
import type { PageResult } from '$lib/types';
import type { PageServerLoad } from './$types';

interface Deposit {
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
}

export const load: PageServerLoad = async ({ fetch, url }) => {
  const filters = new URLSearchParams();
  for (const name of ['page', 'limit', 'kind', 'q', 'order']) {
    const value = url.searchParams.get(name);
    if (value) filters.set(name, value);
  }
  filters.set('chart', '1');
  if (!filters.has('limit')) filters.set('limit', '10');
  return {
    asOf: new Date().toISOString(),
    kind: filters.get('kind'),
    result: await api<PageResult<Deposit> & { history?: { date: string; count: number }[] }>(
      fetch,
      'deposits',
      filters,
    ),
  };
};
