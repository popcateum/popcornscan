<script lang="ts">
  import { invalidate } from '$app/navigation';
  import { onMount } from 'svelte';
  import { utc } from '$lib/display';
  import type { PageData } from './$types';
  import ListHeading from '$lib/lists/ListHeading.svelte';
  import ListTable from '$lib/lists/ListTable.svelte';
  import { useTimeFormat } from '$lib/lists/time-format.svelte';
  import '$lib/lists/list.css';
  const dateFormat = useTimeFormat();

  let { data }: { data: PageData } = $props();

  onMount(() => {
    if (data.schedule.mode !== 'live') return;
    const refresh = () => {
      if (document.visibilityState === 'visible') void invalidate('explorer:scheduled');
    };
    const timer = setInterval(refresh, Math.max(3000, data.schedule.seconds_per_slot * 1000));
    document.addEventListener('visibilitychange', refresh);
    return () => {
      clearInterval(timer);
      document.removeEventListener('visibilitychange', refresh);
    };
  });

  function startsIn(seconds: number) {
    const minutes = Math.floor(seconds / 60);
    const remainder = seconds % 60;
    return minutes ? `${minutes}m ${remainder}s` : `${remainder}s`;
  }
</script>

<svelte:head><title>Scheduled Blocks | {data.brandName}</title></svelte:head>
{#snippet description()}Upcoming slots projected from the chain’s genesis time and slot duration.{#if data.schedule.as_of}
    {data.schedule.mode === 'demo' ? 'Demo snapshot' : 'As of'} {utc(data.schedule.as_of)} UTC.{/if}{/snippet}
<main class="list-page">
  <ListHeading title="Scheduled Blocks" {description} />
  <div class="container">
    <ListTable
      result={data.result}
      noun="scheduled slots"
      placeholder="Search for slot number"
      sizes={[10, 15, 25, 32, 50, 100]}
    >
      <table class="list-grid">
        <thead>
          <tr>
            <th>Epoch</th><th>Slot</th><th>Pos</th><th>Status</th><th>
              <button
                class="list-date-toggle"
                onclick={dateFormat.toggle}
                title={dateFormat.utc ? 'Show countdown' : 'Show UTC date and time'}
              >
                {dateFormat.utc ? 'DateTime (UTC)' : 'Starts in'}
              </button>
            </th><th>Proposer</th>
          </tr>
        </thead>
        <tbody>
          {#each data.result.items as slot (slot.slot)}
            <tr>
              <td>{slot.epoch}</td><td>{slot.slot}</td><td>
                {slot.position} of {data.schedule.slots_per_epoch}
              </td>
              <td class="list-dim">scheduled</td><td title={utc(slot.timestamp) + ' UTC'}>
                {dateFormat.utc ? utc(slot.timestamp) : startsIn(slot.starts_in_seconds)}
              </td>
              <td>
                {#if slot.proposer_index != null}<a href={'/validators/' + slot.proposer_index}>
                    {slot.proposer_index}
                  </a>{:else}<span title="Proposer duty unavailable">—</span>{/if}
              </td>
            </tr>
          {:else}<tr>
              <td class="list-empty" colspan="6">
                {data.schedule.status === 'stale'
                  ? 'Waiting for a recent chain head to update the schedule.'
                  : data.schedule.status === 'awaiting_sync'
                    ? 'Waiting for the first indexed slot.'
                    : 'No scheduled slots match this selection.'}
              </td>
            </tr>{/each}
        </tbody>
      </table>
    </ListTable>
  </div>
</main>
