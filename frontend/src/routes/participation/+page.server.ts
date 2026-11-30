import type { PageServerLoad } from './$types';
import { api } from '$lib/server/api';
import type { ChartSample, Overview } from '$lib/types';

export const load: PageServerLoad = async ({ fetch, url }) => {
  const [history, overview] = await Promise.all([
    api<ChartSample[]>(fetch, 'statistics'),
    api<Overview>(fetch, 'overview'),
  ]);
  return {
    history,
    participation: overview.participation,
    metric: url.searchParams.get('metric') === 'voted' ? ('voted' as const) : ('rate' as const),
  };
};
