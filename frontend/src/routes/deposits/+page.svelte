<script lang="ts">
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import { amount, shortKey, utc } from '$lib/display';
  import { age, listHref } from '$lib/lists/display';
  import { useTimeFormat } from '$lib/lists/time-format.svelte';
  import ListHeading from '$lib/lists/ListHeading.svelte';
  import DepositHistory from '$lib/lists/DepositHistory.svelte';
  import ListSort from '$lib/lists/ListSort.svelte';
  import ListTable from '$lib/lists/ListTable.svelte';
  import type { PageData } from './$types';
  import '$lib/lists/list.css';

  let { data }: { data: PageData } = $props();
  const dateFormat = useTimeFormat();
  const time = $derived(data.mode === 'demo' && data.updated_at ? data.updated_at : data.asOf);
</script>

{#snippet description()}Validator deposits and execution deposit requests received in indexed canonical beacon
  blocks.{/snippet}
{#snippet filters()}
  <select
    class="list-select"
    aria-label="Deposit type"
    onchange={(e) => goto(listHref(page.url, { kind: e.currentTarget.value, page: 1 }))}
  >
    {#each [['', 'All deposits'], ['beacon', 'Beacon deposits'], ['request', 'Execution requests']] as [key, label]}
      <option value={key} selected={(data.kind || '') === key}>{label}</option>
    {/each}
  </select>
{/snippet}
<svelte:head><title>Deposits Received | {data.brandName}</title></svelte:head>
<main class="list-page">
  <ListHeading title="Beacon Deposits Received" crumb="Beacon Deposits" {description} />
  <div class="container">
    <DepositHistory history={data.result.history || []} />
    <ListTable result={data.result} noun="deposits" placeholder="Search for epoch / slot" {filters}>
      <table class="list-grid">
        <thead>
          <tr>
            <th>Validator PubKey</th><th>Epoch</th><ListSort
              label="Slot"
              direction={page.url.searchParams.get('order') === 'asc' ? 'asc' : 'desc'}
            /><th>
              <button
                class="list-date-toggle"
                onclick={dateFormat.toggle}
                title={dateFormat.utc ? 'Show age' : 'Show UTC date and time'}
              >
                {dateFormat.utc ? 'DateTime (UTC)' : 'Age'}
              </button>
            </th><th>Type</th><th>Withdrawal Credentials</th><th>Amount</th>
          </tr>
        </thead>
        <tbody>
          {#each data.result.items as d}
            <tr>
              <td>
                {#if d.validator_index != null}<a href={'/validators/' + d.validator_index} title={d.pubkey}>
                    {shortKey(d.pubkey)}
                  </a>{:else}<span title={d.pubkey}>{shortKey(d.pubkey)}</span>{/if}
              </td>
              <td><a href={'/epochs/' + d.epoch}>{d.epoch}</a></td><td>
                <a href={'/blocks/' + d.slot}>{d.slot}</a>
              </td>
              <td title={utc(d.timestamp) + ' UTC'}>
                {dateFormat.utc ? utc(d.timestamp) : age(d.timestamp, time)}
              </td><td>{d.kind === 'beacon' ? 'Beacon deposit' : 'Execution request'}</td>
              <td title={d.withdrawal_credentials}>{shortKey(d.withdrawal_credentials)}</td><td>
                {amount(d.amount, data.currencySymbol)}
              </td>
            </tr>
          {:else}<tr>
              <td class="list-empty" colspan="7">No deposits match this selection in the indexed blocks.</td>
            </tr>{/each}
        </tbody>
      </table>
    </ListTable>
  </div>
</main>
