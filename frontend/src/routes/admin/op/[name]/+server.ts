import { json } from '@sveltejs/kit';
import { adminIssue, adminRequest } from '$lib/server/admin';
import type { RequestHandler } from './$types';
export const POST: RequestHandler = async (event) => {
  if (!event.request.headers.get('content-type')?.startsWith('application/json'))
    return json({ error: 'Use JSON.' }, { status: 415 });
  const input = await event.request.json().catch(() => null);
  if (!input || typeof input !== 'object' || Array.isArray(input))
    return json({ error: 'Invalid arguments.' }, { status: 400 });
  const res = await adminRequest(event, 'op/' + encodeURIComponent(event.params.name), input);
  if (!res.ok) return json({ error: await adminIssue(res) }, { status: res.status });
  return json(await res.json(), { headers: { 'cache-control': 'no-store' } });
};
