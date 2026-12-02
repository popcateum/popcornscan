import type { LayoutServerLoad } from './$types';
import { env } from '$env/dynamic/private';
import { api } from '$lib/server/api';
import { DEFAULT_BRAND_NAME, type Branding, type Health } from '$lib/types';

export const load: LayoutServerLoad = async ({ fetch, depends }) => {
  depends('explorer:branding');
  const [health, branding] = await Promise.all([
    api<Health>(fetch, 'health').catch(() => null),
    api<Branding>(fetch, 'branding').catch(() => null)
  ]);
  return {
    ...(health ?? { mode: null, current_epoch: null, current_slot: null, first_slot: null,
      finalized_slot: null, updated_at: null, genesis_time: null, slots_per_epoch: null, seconds_per_slot: null }),
    branding,
    brandName: branding?.headerTitle || DEFAULT_BRAND_NAME,
    network: branding?.displayName || health?.network || 'Beacon Chain',
    networkExplorerUrl: (health?.network ?? branding?.displayName) === 'Popcateum Mainnet' ? 'https://popcatscan.popcateum.org/' : '/',
    currencySymbol: branding?.currencySymbol || env.CURRENCY_SYMBOL?.trim() || 'ETH'
  };
};
