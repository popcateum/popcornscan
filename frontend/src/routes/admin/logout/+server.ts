import { error, redirect } from '@sveltejs/kit';
import { adminRequest, sessionCookie } from '$lib/server/admin';
import type { RequestHandler } from './$types';
export const POST: RequestHandler = async (event) => {
  const res = await adminRequest(event, 'logout', {});
  if (!res.ok && res.status !== 401) error(res.status, 'Could not sign out. Please try again.');
  event.cookies.delete(sessionCookie, { path: '/admin' });
  redirect(303, '/admin/login');
};
