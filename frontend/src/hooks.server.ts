import { json, type Handle } from '@sveltejs/kit';
import { env } from '$env/dynamic/private';
import { adminAccess } from '$lib/server/cloudflare-access';
import { isSameOriginWrite } from '$lib/server/request-origin';

const agentEndpoints = new Set(['/mcp', '/oauth/token', '/oauth/revoke']);

const verifyAccess = env.CF_ACCESS_REQUIRED === 'true' || env.CF_ACCESS_TEAM_DOMAIN || env.CF_ACCESS_AUD
  ? adminAccess(env.CF_ACCESS_TEAM_DOMAIN, env.CF_ACCESS_AUD)
  : null;

export const handle: Handle = async ({ event, resolve }) => {
  const admin = /^\/admin(?:\/|$)/.test(event.url.pathname) || /^\/admin(?:\/|$)/.test(event.route.id ?? '');
  if (admin && verifyAccess && !await verifyAccess(event.request.headers.get('cf-access-jwt-assertion'))) {
    return new Response('Sign in through Cloudflare Access to open administration.', {
      status: 403, headers: { 'cache-control': 'private, no-store' }
    });
  }
  const write = !['GET', 'HEAD', 'OPTIONS'].includes(event.request.method);
  if (write && !agentEndpoints.has(event.url.pathname) && !isSameOriginWrite(event.url, event.request.headers)) {
    return json({ error: 'Invalid request origin.' }, { status: 403, headers: { 'cache-control': 'no-store' } });
  }
  const res = await resolve(event);
  if (admin) {
    res.headers.set('cache-control', 'private, no-store');
    res.headers.set('x-robots-tag', 'noindex, nofollow');
    res.headers.set('x-frame-options', 'DENY');
    res.headers.set('referrer-policy', 'same-origin');
  }
  return res;
};
