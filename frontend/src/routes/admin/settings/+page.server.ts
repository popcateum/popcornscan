import type { PageServerLoad } from './$types';
import { adminOp } from '$lib/server/admin';
import type { Settings } from '$lib/admin/settings';
export const load: PageServerLoad = async (event) => {
  await event.parent();
  return { settings: await adminOp<Settings>(event, 'get_settings') };
};
