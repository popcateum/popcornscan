import { fail, redirect } from '@sveltejs/kit';
import { adminIssue, adminRequest } from '$lib/server/admin';
import type { Actions } from './$types';
export const actions: Actions = {
  default: async (event) => {
    const f = await event.request.formData();
    const res = await adminRequest(event, 'setup', {
      login: f.get('login'),
      password: f.get('password'),
      invitation: f.get('invitation'),
    });
    if (!res.ok) return fail(res.status, { issue: await adminIssue(res) });
    redirect(303, '/admin/login?created=1');
  },
};
