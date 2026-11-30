<script lang="ts">
  import type { Block } from '$lib/types';
  import { fmt, stateColor, utc } from '$lib/display';
  let { rows }: { rows: Block[] } = $props();
</script>

{#if rows.length}
  <div class="table-scroll" role="region" aria-label="Blocks table">
    <table class="db-table">
      <thead><tr><th>Epoch</th><th>Slot</th><th>Pos</th><th>Status</th><th>DateTime (UTC)</th><th>Proposer</th><th>Att</th></tr></thead>
      <tbody>
        {#each rows as b}
          <tr>
            <td><a href={'/epochs/' + b.epoch}>{b.epoch}</a></td>
            <td><a href={'/blocks/' + (b.status === 'forked' ? b.block_root : b.slot)}>{b.slot}</a></td>
            <td>{b.position}</td><td class={stateColor(b.status)}>{b.status}</td><td>{utc(b.timestamp)}</td>
            <td>{#if b.proposer_index != null}<a href={'/validators/' + b.proposer_index}>{b.proposer_index}</a>{:else}—{/if}</td>
            <td>{fmt(b.attestations)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else}
  <p class="empty">No indexed blocks match this selection.</p>
{/if}
