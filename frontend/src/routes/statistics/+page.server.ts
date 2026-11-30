import type { PageServerLoad } from './$types';
import { api } from '$lib/server/api';
import type { ChartSample } from '$lib/types';

export const load: PageServerLoad = async ({ fetch }) => ({
  history: await api<ChartSample[]>(fetch, 'statistics'),
});
