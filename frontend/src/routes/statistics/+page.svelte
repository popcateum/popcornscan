<script lang="ts">
  import StatsHeader from '$lib/StatsHeader.svelte';
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const charts = $derived([
    {
      name: (data.currencySymbol === 'ETH' ? 'Ether' : data.currencySymbol) + ' Voted',
      href: '/participation?metric=voted',
      values: data.history.map((p) => p.voted),
    },
    { name: 'Network Participation Rate', href: '/participation', values: data.history.map((p) => p.rate) },
  ]);
  function line(values: (number | null)[]) {
    const rows = values.filter((v) => v != null),
      min = Math.min(...rows),
      max = Math.max(...rows);
    return rows
      .map(
        (v, i) =>
          (i * 200) / Math.max(1, rows.length - 1) +
          ',' +
          (max === min ? 45 : 75 - (64 * (v - min)) / (max - min)),
      )
      .join(' ');
  }
</script>

<svelte:head><title>Charts | {data.brandName}</title></svelte:head>
<main class="container directory">
  <StatsHeader title="Charts" description={'Charts for the ' + data.network + ' beacon chain.'} directory />
  <div class="cards">
    {#each charts as chart}
      <a class="panel chart-card" href={chart.href}>
        <h2>{chart.name}</h2>
        {#if chart.values.some((v) => v != null)}
          <svg viewBox="0 0 200 85" preserveAspectRatio="none" aria-hidden="true">
            <path d="M0 20h200m-200 30h200m-200 30h200" stroke="var(--line)" /><polyline
              points={line(chart.values)}
              stroke="#6984aa"
              fill="none"
              stroke-width="1.4"
              vector-effect="non-scaling-stroke"
            />
          </svg>
        {:else}<span>No measurements yet</span>{/if}
      </a>
    {/each}
  </div>
</main>

<style>
  .directory {
    min-height: 60vh;
    padding-bottom: 4rem;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 15rem), 20rem));
    gap: 1.5rem;
    margin-top: 1.5rem;
  }
  .chart-card {
    display: block;
    padding: 1rem;
    color: var(--ink);
  }
  h2 {
    font-size: 1rem;
    margin-bottom: 0.8rem;
  }
  svg {
    width: 100%;
    height: 85px;
  }
  span {
    font-size: 0.85rem;
    color: var(--muted);
  }
</style>
