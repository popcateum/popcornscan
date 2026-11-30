import type { PageServerLoad } from './$types';
import { adminOp } from '$lib/server/admin';

type Dashboard = { settingsProposals: number; activeAgents: number; admins: number };

export const load: PageServerLoad = async (event) => {
  await event.parent();
  return { dashboard: await adminOp<Dashboard>(event, 'get_dashboard') };
};
