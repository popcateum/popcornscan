const loopbackNames = ['localhost', '127.0.0.1', '[::1]'];

/** adapter-node can pin url.origin via ORIGIN even when the browser used a loopback alias. */
export function isSameOriginWrite(url: URL, headers: Headers): boolean {
  let target = url.origin;
  if (loopbackNames.includes(url.hostname)) {
    const port = url.port ? ':' + url.port : '';
    const host = headers.get('host')?.toLowerCase();
    const name = loopbackNames.find((name) => name + port === host);
    if (!name) return false;
    target = url.protocol + '//' + name + port;
  }

  const site = headers.get('sec-fetch-site');
  if (site && site !== 'same-origin') return false;
  const origin = headers.get('origin');
  if (origin !== null && origin !== 'null') return origin === target;

  // Some clients redact Origin on native form posts. Require a same-origin Referer
  // in that case. A bare null or a request with no provenance still fails closed.
  try {
    return new URL(headers.get('referer') ?? '').origin === target;
  } catch {
    return false;
  }
}
