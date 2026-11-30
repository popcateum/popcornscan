import type { Branding } from '$lib/types';

export type AssetSlot = 'siteLogo' | 'chainLogo' | 'favicon';

export type Settings = {
  branding: Branding;
  brandHistory: { revision: number; headerTitle: string | null; actor: string; at: string }[];
  defaults: { chainName: string; currencySymbol: string };
  rpcCandidates: string[];
  runtime: {
    desired: { revision: number; rpc: string };
    services: { service: string; revision: number; rpc: string; appliedAt: string; lastSeen: string; online: boolean; error: string | null }[];
    indexed: { height: number | null; first: number | null; genesis: string | null; mode: string | null };
  };
};
