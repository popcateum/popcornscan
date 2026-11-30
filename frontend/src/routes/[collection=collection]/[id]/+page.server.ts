import type { PageServerLoad } from './$types';
import { error, isHttpError } from '@sveltejs/kit';
import { api } from '$lib/server/api';
import type { Block, Epoch, Validator, PageResult } from '$lib/types';
import type { DepositRecord } from '$lib/details/presentation';

export const load: PageServerLoad = async ({ fetch, params, url, parent }) => {
  const { collection, id } = params;
  if (!/^(?:\d{1,19}|0x[0-9a-f]{64}|0x[0-9a-f]{96})$/i.test(id) || collection === 'leaderboard') {
    error(404, 'This explorer record could not be found.');
  }
  const summary = await parent();
  const common = {
    now: new Date().toISOString(),
    firstSlot: summary.first_slot ?? null,
    head: summary.current_slot,
    finalizedSlot: summary.finalized_slot ?? null,
    genesis: summary.genesis_time ?? null,
    epochLength: summary.slots_per_epoch ?? null,
    slotDuration: summary.seconds_per_slot ?? null
  };
  const path = `${collection}/${encodeURIComponent(id)}`;
  const requestedTab = url.searchParams.get('tab') || 'overview';
  const page = url.searchParams.get('page') || '1';
  if (!/^[1-9]\d{0,8}$/.test(page)) error(400, 'Invalid page number.');
  if (collection === 'epochs') {
    return { ...common, kind: 'epoch' as const, record: await api<Epoch>(fetch, path) };
  }
  if (collection === 'validators') {
    const record = await api<Validator>(fetch, path);
    const tabs = ['overview', 'proposals', 'deposits', 'stats'];
    const tab = tabs.includes(requestedTab) ? requestedTab : 'overview';
    const [proposals, deposits] = await Promise.all([
      api<PageResult<Block>>(
        fetch,
        'blocks',
        new URLSearchParams({
          proposer: String(record.index),
          page: tab === 'proposals' ? page : '1',
          limit: tab === 'proposals' ? '25' : '1'
        })
      ),
      api<PageResult<DepositRecord>>(
        fetch,
        'deposits',
        new URLSearchParams({
          pubkey: record.pubkey,
          page: tab === 'deposits' ? page : '1',
          limit: tab === 'deposits' ? '25' : '1'
        })
      )
    ]);
    return { ...common, kind: 'validator' as const, record, tab, proposals, deposits };
  }
  const record = await api<Block>(fetch, path);
  const tabs = [{ key: 'overview', name: 'Overview' }];
  if (record.status === 'proposed' && record.deposits)
    tabs.push({ key: 'deposits', name: 'Deposits (' + record.deposits + ')' });
  if (record.voluntary_exit_records?.length)
    tabs.push({ key: 'exits', name: 'Voluntary Exits (' + record.voluntary_exit_records.length + ')' });
  if (record.proposer_slashing_records?.length)
    tabs.push({
      key: 'proposer-slashings',
      name: 'Proposer Slashings (' + record.proposer_slashing_records.length + ')'
    });
  if (record.attester_slashing_records?.length)
    tabs.push({
      key: 'attester-slashings',
      name: 'Attester Slashings (' + record.attester_slashing_records.length + ')'
    });
  const tab = tabs.some((t) => t.key === requestedTab) ? requestedTab : 'overview';
  const proposer =
    record.proposer_index == null
      ? null
      : await api<Validator>(fetch, 'validators/' + record.proposer_index).catch((e) => {
          if (isHttpError(e, 404)) return null;
          throw e;
        });
  const deposits =
    tab !== 'deposits'
      ? null
      : await api<PageResult<DepositRecord>>(
          fetch,
          'deposits',
          new URLSearchParams({ slot: String(record.slot), page, limit: '25' })
        );
  return { ...common, kind: 'block' as const, record, proposer, tabs, tab, deposits };
};
