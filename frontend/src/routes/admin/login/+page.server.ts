import { fail, redirect } from '@sveltejs/kit';
import { adminIssue, adminRequest, sessionCookie, safeNext } from '$lib/server/admin';
import type { Actions } from './$types';
export const actions: Actions = {
  default: async (event) => {
    const form = await event.request.formData();
    const res = await adminRequest(event, 'login', {
      login: form.get('login'),
      password: form.get('password'),
    });
    if (!res.ok) return fail(res.status, { issue: await adminIssue(res) });
    const { session } = await res.json();
    if (typeof session !== 'string' || !session.length) return fail(502, { issue: 'The sign-in response was incomplete.' });
    event.cookies.set(sessionCookie, session, {
      httpOnly: true,
      sameSite: 'lax',
      secure: event.url.protocol === 'https:',
      path: '/admin',
      maxAge: 8 * 3600,
    });
    redirect(303, safeNext(event.url.searchParams.get('next')));
  },
};
