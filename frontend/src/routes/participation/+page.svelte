<script lang="ts">
  import type { PageData } from './$types';
  import { pct, utc } from '$lib/display';
  import HistoryChart from '$lib/HistoryChart.svelte';
  import StatsHeader from '$lib/StatsHeader.svelte';
  import '$lib/explorer.css';
  let { data }: { data: PageData } = $props();
  const title = $derived(
    data.metric === 'voted'
      ? (data.currencySymbol === 'ETH' ? 'Ether' : data.currencySymbol) + ' Voted'
      : 'Network Participation Rate',
  );
  const description = $derived(
    data.metric === 'voted'
      ? 'Voting stake participating on the ' + data.network + ' beacon chain.'
      : 'Validator participation rate for target attestations.',
  );
</script>

<svelte:head><title>{title} | {data.brandName}</title></svelte:head>
<main class="container stats-page">
  <StatsHeader {title} {description} />
  {#key data.metric}
    <HistoryChart
      history={data.history}
      metric={data.metric}
      {title}
      unit={data.metric === 'rate' ? '%' : data.currencySymbol}
      network={data.network}
      brandName={data.brandName}
    />
  {/key}
  {#if data.metric === 'rate' && data.participation.length}
    <details class="samples">
      <summary>Participation by epoch · last 24 hours</summary>
      <div class="table-scroll explorer">
        <table class="db-table">
          <thead><tr><th>Epoch</th><th>Start time (UTC)</th><th>Participation</th></tr></thead>
          <tbody>
            {#each [...data.participation].reverse() as p}<tr>
                <td><a href={'/epochs/' + p.epoch}>{p.epoch}</a></td><td>{utc(p.timestamp)}</td><td>
                  {pct(p.rate)}
                </td>
              </tr>{/each}
          </tbody>
        </table>
      </div>
    </details>
  {/if}
</main>

<style>
  .stats-page {
    padding-bottom: 4rem;
  }
  .samples {
    margin-top: 0.9rem;
    color: var(--muted);
    font-size: 0.85rem;
  }
  summary {
    cursor: pointer;
    width: fit-content;
  }
  .samples .explorer {
    min-height: 0;
    padding: 1rem 0 0;
  }
</style>
