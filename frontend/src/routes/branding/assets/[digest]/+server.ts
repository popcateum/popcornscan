import { error } from '@sveltejs/kit';
import { apiUrl } from '$lib/server/api';
import type { RequestHandler } from './$types';

export const GET: RequestHandler = async ({ fetch, params }) => {
  if (!/^[a-f0-9]{64}$/.test(params.digest)) error(404, 'Unknown brand image.');
  const response = await fetch(apiUrl('branding/assets/' + params.digest), { signal: AbortSignal.timeout(8000) })
    .catch(() => error(503, 'Brand image unavailable.'));
  if (!response.ok) error(response.status === 404 ? 404 : 502, 'Brand image unavailable.');
  if (response.headers.get('content-type') !== 'image/webp') error(502, 'Unexpected brand image format.');
  return new Response(response.body, {
    headers: {
      'content-type': 'image/webp',
      'cache-control': 'public, max-age=31536000, immutable',
      'x-content-type-options': 'nosniff'
    }
  });
};
