import { json, type Handle } from '@sveltejs/kit';
import { isSameOriginWrite } from '$lib/server/request-origin';

const agentEndpoints = new Set(['/mcp', '/oauth/token', '/oauth/revoke']);

export const handle: Handle = async ({ event, resolve }) => {
  const write = !['GET', 'HEAD', 'OPTIONS'].includes(event.request.method);
  if (write && !agentEndpoints.has(event.url.pathname) && !isSameOriginWrite(event.url, event.request.headers)) {
    return json({ error: 'Invalid request origin.' }, { status: 403, headers: { 'cache-control': 'no-store' } });
  }
  const res = await resolve(event);
  if (/^\/admin(?:\/|$)/.test(event.url.pathname) || event.route.id?.startsWith('/admin')) {
    res.headers.set('cache-control', 'private, no-store');
    res.headers.set('x-robots-tag', 'noindex, nofollow');
    res.headers.set('x-frame-options', 'DENY');
    res.headers.set('referrer-policy', 'same-origin');
  }
  return res;
};
