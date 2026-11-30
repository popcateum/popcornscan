import { api } from '$lib/server/api';
import { error } from '@sveltejs/kit';
import type { PageServerLoad } from './$types';

interface Schedule {
  mode: 'demo' | 'live';
  status: 'ready' | 'awaiting_sync' | 'stale';
  as_of: string | null;
  slots_per_epoch: number;
  seconds_per_slot: number;
  items: {
    slot: number;
    epoch: number;
    position: number;
    timestamp: string;
    starts_in_seconds: number;
    proposer_index: number | null;
  }[];
}

export const load: PageServerLoad = async ({ fetch, url, depends }) => {
  depends('explorer:scheduled');
  const page = Number(url.searchParams.get('page') || 1);
  const limit = Number(url.searchParams.get('limit') || 10);
  if (!Number.isSafeInteger(page) || page < 1 || !Number.isInteger(limit) || limit < 1 || limit > 100) {
    error(400, 'Choose a positive page number and a page size between 1 and 100.');
  }
  const schedule = await api<Schedule>(fetch, 'scheduled');
  const q = url.searchParams.get('q')?.trim();
  const rows = q ? schedule.items.filter((s) => String(s.slot) === q) : schedule.items;
  const start = (page - 1) * limit;
  const { items: _items, ...clock } = schedule;
  return {
    schedule: clock,
    result: { items: rows.slice(start, start + limit), total: rows.length, page, limit },
  };
};
