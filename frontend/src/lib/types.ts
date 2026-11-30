export type Mode = 'demo' | 'live';
export const DEFAULT_BRAND_NAME = 'PopcornScan';
export interface Branding {
  revision: number;
  headerTitle: string;
  displayName: string | null;
  currencySymbol: string | null;
  siteLogo: string | null;
  chainLogo: string | null;
  favicon: string | null;
}
export interface Health {
  network: string;
  mode: Mode;
  current_epoch: number | null;
  current_slot: number | null;
  slots_per_epoch: number;
  seconds_per_slot: number;
  genesis_time: number | null;
  finalized_slot: number | null;
  first_slot: number | null;
  updated_at: string | null;
}
export interface Block {
  slot: number;
  epoch: number;
  position: number;
  status: 'proposed' | 'skipped' | 'forked';
  timestamp: string;
  proposer_index: number | null;
  block_root: string | null;
  parent_root: string | null;
  state_root: string | null;
  attestations: number | null;
  execution_block_number: number | null;
  execution_block_hash: string | null;
  transactions: number | null;
  graffiti: string | null;
  graffiti_text: string | null;
  deposits: number | null;
  proposer_slashings: number | null;
  attester_slashings: number | null;
  voluntary_exits: number | null;
  signature?: string | null;
  randao_reveal?: string | null;
  eth1_block_hash?: string | null;
  eth1_deposit_root?: string | null;
  eth1_deposit_count?: number | null;
  proposer_slashing_records?: unknown[] | null;
  attester_slashing_records?: unknown[] | null;
  voluntary_exit_records?: unknown[] | null;
}
export interface Epoch {
  epoch: number;
  start_slot: number;
  end_slot: number;
  timestamp: string;
  proposed_blocks: number;
  skipped_blocks: number;
  participation_rate: number | null;
  finalized: boolean | null;
  attestations: number;
  deposits: number | null;
  voluntary_exits: number | null;
  proposer_slashings: number | null;
  attester_slashings: number | null;
  forked_blocks: number;
  voted_ether: number | null;
  eligible_ether: number | null;
}
export interface Validator {
  index: number;
  pubkey: string;
  status: string;
  balance: number;
  effective_balance: number;
  activation_epoch: number | null;
  activation_eligibility_epoch: number | null;
  deposits_amount?: number;
  exit_epoch: number | null;
  withdrawal_credentials: string | null;
  slashed: boolean;
}
export interface Participation {
  epoch: number;
  rate: number;
  timestamp: string;
}
export interface Overview extends Pick<Health, 'network' | 'mode' | 'current_epoch' | 'current_slot'> {
  finalized_epoch: number | null;
  finalized_slot: number | null;
  active_validators: number | null;
  pending_validators: number | null;
  voted_ether: number | null;
  eligible_ether: number | null;
  slots_per_epoch: number | null;
  seconds_per_slot: number | null;
  updated_at: string | null;
  participation: Participation[];
  validator_snapshot_slot: number | null;
  latest_blocks: Block[];
  leaderboard: Validator[];
}
export interface PageResult<T> {
  items: T[];
  total: number;
  page: number;
  limit: number;
}
export interface SearchMatch {
  type: 'block' | 'epoch' | 'validator';
  id: number;
  label: string;
  root?: string | null;
}

export interface ValidatorCounts {
  total: number;
  active: number;
  pending: number;
  exited: number;
  slashed: number;
}

export interface ChartSample {
  timestamp: string;
  rate: number | null;
  voted: number | null;
  eligible: number | null;
}
