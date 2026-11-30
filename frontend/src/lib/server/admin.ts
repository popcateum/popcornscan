import { error, type RequestEvent } from '@sveltejs/kit';
import { env } from '$env/dynamic/private';

type ServerContext = Pick<RequestEvent, 'cookies'>;
export const sessionCookie = 'popcornscan_admin';
export type Staff = { id: string; login: string; role: 'owner' | 'reviewer' | 'viewer' };

export async function adminRequest(event: ServerContext, path: string, args?: unknown) {
  const session = event.cookies.get(sessionCookie);
  const headers = new Headers({ Accept: 'application/json' });
  if (session) headers.set('Authorization', 'Bearer ' + session);
  if (args !== undefined) headers.set('Content-Type', 'application/json');
  try {
    return await fetch(new URL('/api/admin/' + path, env.API_BASE_URL || 'http://127.0.0.1:8082'), {
      method: args === undefined ? 'GET' : 'POST',
      headers,
      body: args === undefined ? undefined : JSON.stringify(args),
      redirect: 'error',
      cache: 'no-store',
      signal: AbortSignal.timeout(45000),
    });
  } catch {
    error(503, 'The administration API is unavailable.');
  }
}
export async function adminOp<T = Record<string, any>>(
  event: ServerContext,
  name: string,
  args: unknown = {},
): Promise<T> {
  const res = await adminRequest(event, 'op/' + encodeURIComponent(name), args);
  if (!res.ok) error(res.status, await adminIssue(res));
  return res.json();
}
export function safeNext(input: string | null) {
  if (!input || input.includes('\\') || /[\r\n]/.test(input)) return '/admin';
  const base = new URL('https://admin.invalid');
  try {
    const target = new URL(input, base);
    if (
      target.origin === base.origin &&
      /^\/admin(?:\/|$)/.test(target.pathname) &&
      !/^\/admin\/(?:login|setup|logout)(?:\/|$)/.test(target.pathname)
    )
      return target.pathname + target.search;
  } catch {
    /* fall through to the dashboard */
  }
  return '/admin';
}

export async function adminIssue(res: Response) {
  if (res.status >= 500) return 'The administration service could not complete the request.';
  const text = (await res.text()).slice(0, 400).trim();
  return text && !text.startsWith('<') ? text : 'The request could not be completed.';
}
