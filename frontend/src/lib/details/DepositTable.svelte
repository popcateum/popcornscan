<script lang="ts">
  import type { PageResult } from '$lib/types';
  import type { DepositRecord } from './presentation';
  import { coins, dateUTC } from './presentation';
  import { shortKey } from '$lib/display';
  import DetailPager from './DetailPager.svelte';
  let { result, ticker, tab }: { result: PageResult<DepositRecord>; ticker: string; tab: string } = $props();
</script>

{#if result.items.length}
  <div class="scan-table-scroll">
    <table class="scan-table">
      <thead>
        <tr>
          <th>Epoch</th><th>Slot</th><th>DateTime (UTC)</th><th>Withdrawal Credentials</th><th>Amount</th><th>
            Type
          </th>
        </tr>
      </thead>
      <tbody>
        {#each result.items as d}
          <tr>
            <td><a href={'/epochs/' + d.epoch}>{d.epoch}</a></td><td>
              <a href={'/blocks/' + d.slot}>{d.slot}</a>
            </td><td>{dateUTC(d.timestamp)}</td><td title={d.withdrawal_credentials}>
              {shortKey(d.withdrawal_credentials)}
            </td><td>{coins(d.amount, ticker)}</td><td>
              {d.kind === 'beacon' ? 'Beacon deposit' : 'Execution request'}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
{:else}<p class="scan-empty">There are no indexed deposits on this page.</p>{/if}
<DetailPager {result} {tab} />
