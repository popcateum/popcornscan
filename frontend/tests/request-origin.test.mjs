import assert from 'node:assert/strict';
import test from 'node:test';
import { isSameOriginWrite } from '../src/lib/server/request-origin.ts';

const local = new URL('http://localhost:3002/admin/login');
const allowed = (headers, url = local) => isSameOriginWrite(url, new Headers(headers));

test('local writes must match the address and port the browser actually used', () => {
  for (const host of ['localhost:3002', '127.0.0.1:3002', '[::1]:3002']) {
    assert.equal(allowed({ host, origin: 'http://' + host }), true);
  }
  for (const [host, origin] of [
    ['localhost:3002', 'http://127.0.0.1:3002'],
    ['127.0.0.1:3002', 'https://127.0.0.1:3002'],
    ['localhost:3003', 'http://localhost:3003'],
    ['outside.example', 'http://outside.example']
  ]) {
    assert.equal(allowed({ host, origin, 'x-forwarded-host': 'localhost:3002' }), false);
  }
});

test('redacted Origin needs a matching Referer and no contradictory browser metadata', () => {
  const host = '127.0.0.1:3002';
  const referer = 'http://' + host + '/admin/login?next=%2Fadmin';
  assert.equal(allowed({ host, referer }), true);
  assert.equal(allowed({ host, referer, origin: 'null', 'sec-fetch-site': 'same-origin' }), true);
  for (const headers of [
    {}, { origin: 'null' }, { referer: 'invalid' }, { referer: 'https://outside.example/' },
    { referer, origin: 'https://outside.example' }, { referer, 'sec-fetch-site': 'cross-site' }
  ]) {
    assert.equal(allowed({ host, ...headers }), false);
  }
});

test('public deployments use the configured origin even behind a proxy', () => {
  const url = new URL('https://explorer.example/admin');
  assert.equal(allowed({ host: 'web:3000', origin: url.origin }, url), true);
  assert.equal(allowed({ host: 'web:3000', origin: 'http://web:3000' }, url), false);
  assert.equal(allowed({ host: 'localhost:3002', origin: local.origin }, url), false);
});
