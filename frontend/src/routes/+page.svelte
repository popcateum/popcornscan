<script lang="ts">
  import { onMount } from 'svelte';
  import { invalidateAll } from '$app/navigation';
  import type { PageData } from './$types';
  import Icon from '$lib/components/Icon.svelte';
  import SearchBox from '$lib/components/SearchBox.svelte';
  import Metric from '$lib/components/Metric.svelte';
  import ParticipationChart from '$lib/components/ParticipationChart.svelte';
  import { amount, fmt, pct, utc } from '$lib/display';
  import { useTimeFormat } from '$lib/lists/time-format.svelte';

  let { data }: { data: PageData } = $props();
  const timeFormat = useTimeFormat();
  let now = $state<number | null>(null);

  const resources = [
    { title: 'About the Beacon Chain', links: [
      { title: 'Ethereum Consensus Specifications', href: 'https://github.com/ethereum/consensus-specs' },
      { title: 'Beacon Chain Guide', href: 'https://ethereum.org/en/roadmap/beacon-chain/' },
      { title: 'Beacon Chain Blocks', href: 'https://ethereum.org/en/developers/docs/blocks/' },
      { title: 'Proof of Stake', href: 'https://ethereum.org/en/developers/docs/consensus-mechanisms/pos/' }
    ] },
    { title: 'Resources', links: [
      { title: 'Ethereum Staking Launchpad', href: 'https://launchpad.ethereum.org/' },
      { title: 'Beacon Node API', href: 'https://ethereum.github.io/beacon-APIs/' },
      { title: 'Beacon Chain Protocol', href: 'https://github.com/ethereum/consensus-specs/blob/master/specs/phase0/beacon-chain.md' },
      { title: 'Node and Client Guide', href: 'https://ethereum.org/en/developers/docs/nodes-and-clients/' },
      { title: 'Ethereum Developer Documentation', href: 'https://ethereum.org/en/developers/docs/' }
    ] },
    { title: 'Client Implementations', links: [
      { title: 'Prysm', href: 'https://github.com/OffchainLabs/prysm' },
      { title: 'Lighthouse', href: 'https://github.com/sigp/lighthouse' },
      { title: 'Nimbus', href: 'https://github.com/status-im/nimbus-eth2' },
      { title: 'Teku', href: 'https://github.com/Consensys/teku' },
      { title: 'Lodestar', href: 'https://github.com/ChainSafe/lodestar' }
    ] }
  ];

  const overview = $derived(data.overview);
  const stakeUnit = $derived(data.currencySymbol === 'ETH' ? 'Ether' : data.currencySymbol);
  const referenceTime = $derived(overview?.mode === 'demo' || now == null
    ? (overview?.updated_at ? Date.parse(overview.updated_at) : null) : now);
  const votedRate = $derived(overview?.voted_ether != null && overview.eligible_ether
    ? '(' + pct(100 * overview.voted_ether / overview.eligible_ether) + ')' : '');

  onMount(() => {
    now = Date.now();
    let fetching = false;
    const timer = window.setInterval(async () => {
      if (document.hidden || fetching || data.overview?.mode !== 'live') return;
      now = Date.now();
      fetching = true;
      try { await invalidateAll(); } finally { fetching = false; }
    }, 15000);
    return () => window.clearInterval(timer);
  });

  function age(timestamp: string, reference: number | null) {
    if (reference == null) return '—';
    const seconds = Math.max(0, Math.floor((reference - Date.parse(timestamp)) / 1000));
    if (seconds === 0) return 'just now';
    if (seconds < 60) return seconds + (seconds === 1 ? ' sec ago' : ' secs ago');
    const minutes = Math.floor(seconds / 60);
    if (minutes < 60) return minutes + (minutes === 1 ? ' min ago' : ' mins ago');
    const hours = Math.floor(minutes / 60);
    if (hours < 24) return hours + (hours === 1 ? ' hr ago' : ' hrs ago');
    const days = Math.floor(hours / 24);
    return days + (days === 1 ? ' day ago' : ' days ago');
  }
</script>

<svelte:head>
  <title>{data.brandName} | Beacon Chain Explorer</title>
  <meta name="description" content={'Explore beacon chain epochs, slots, validator balances and network participation on ' + data.brandName + '.'} />
</svelte:head>

<main>
<section class="hero">
  <div class="container">
    <div class="hero-content">
      <h1>The {data.brandName} Explorer for Beacon Chain Blocks and Validators</h1>
      <p>
        {#if overview?.mode === 'demo'}
          <span class="network-name">{data.network}</span> demo snapshot{#if overview.updated_at} <span class="middle">·</span> {utc(overview.updated_at)} UTC{/if}
        {:else if overview?.current_slot != null}
          Indexed beacon chain data from <span class="network-name">{data.network}</span>
        {:else if overview?.mode === 'live'}
          Waiting for the first indexed slot from <span class="network-name">{data.network}</span>
        {:else}
          Search beacon chain epochs, blocks and validators
        {/if}
      </p>
      <div class="hero-search"><SearchBox /></div>
    </div>
  </div>
</section>

<div class="container dashboard">
  {#if data.error}
    <section class="panel error-panel" aria-live="polite">
      <h2>Beacon data unavailable</h2>
      <p>{data.error}</p>
      <button class="view-all" onclick={() => invalidateAll()}>Try again</button>
    </section>
  {:else if overview}
    <section class="panel overview" aria-label="Network overview">
      <div class="metric-column">
        <div class="metric-row">
          <Metric label="Current Epoch" value={overview.current_epoch} href={'/epochs/' + overview.current_epoch} />
          <Metric label="Finalized Epoch" value={overview.finalized_epoch} href={'/epochs/' + overview.finalized_epoch} />
        </div>
        <div class="metric-row">
          <Metric compact label="Current Slot" value={overview.current_slot} href={'/blocks/' + overview.current_slot} />
          <Metric label="Finalized Slot" value={overview.finalized_slot} href={'/blocks/' + overview.finalized_slot} />
        </div>
      </div>
      <div class="metric-column">
        <div class="metric-row">
          <Metric label="Active Validators" value={overview.active_validators} href="/validators?status=active" />
          <Metric label="Pending" value={overview.pending_validators} href="/validators?status=pending" />
        </div>
        <div class="metric-row">
          <Metric label={'Voted ' + stakeUnit} value={overview.voted_ether == null ? null : fmt(Math.round(overview.voted_ether))} href="/participation?metric=voted" note={votedRate} />
          <Metric label={'Eligible ' + stakeUnit} value={overview.eligible_ether == null ? null : fmt(Math.round(overview.eligible_ether))} href="/participation?metric=voted" />
        </div>
      </div>
      <div class="chart-column">
        <h2 class="cap"><a href="/participation">24 Hrs Network Participation Chart</a></h2>
        <ParticipationChart points={overview.participation} />
      </div>
    </section>

    <div class="table-grid">
      <section class="panel table-card" aria-labelledby="blocks-heading">
        <div class="card-heading">
          <h2 id="blocks-heading">Latest Blocks</h2>
          <a class="view-all" href="/blocks" aria-label="View all blocks">View All</a>
        </div>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex (keyboard access for a horizontally scrolling table) -->
        <div class="table-scroll" tabindex="0" role="region" aria-label="Latest blocks table">
          <table>
            <thead><tr>
              <th scope="col">Epoch</th><th scope="col">Slot</th><th scope="col" title="Slot position in the epoch">Pos</th><th scope="col">Status</th>
              <th scope="col"><button class="age-toggle" title={timeFormat.utc ? 'Show age' : overview.mode === 'demo' ? 'Age at snapshot. Show UTC time' : 'Show UTC time'} onclick={timeFormat.toggle}>{timeFormat.utc ? 'DateTime (UTC)' : 'Age'}</button></th>
              <th scope="col" title="Attestations">Att</th>
            </tr></thead>
            <tbody>
              {#each overview.latest_blocks as b}
                <tr>
                  <td><a href={'/epochs/' + b.epoch}>{b.epoch}</a></td>
                  <td><a href={'/blocks/' + b.slot}>{b.slot}</a></td>
                  <td class="quiet">{b.position}{overview.slots_per_epoch ? ' of ' + overview.slots_per_epoch : ''}</td>
                  <td class:positive={b.status === 'proposed'} class:warning={b.status !== 'proposed'}>{b.status}</td>
                  <td><time datetime={b.timestamp} title={utc(b.timestamp) + ' UTC'}>{timeFormat.utc ? utc(b.timestamp) : age(b.timestamp, referenceTime)}</time></td>
                  <td>{fmt(b.attestations)}</td>
                </tr>
              {:else}
                <tr><td colspan="6" class="empty">No indexed blocks yet.</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>

      <section class="panel table-card" aria-labelledby="rank-heading">
        <div class="card-heading">
          <h2 id="rank-heading"><span class="trophy" aria-hidden="true">🏆</span> Validators Leaderboard</h2>
          <a class="view-all" href="/leaderboard" aria-label="View all ranked validators">View All</a>
        </div>
        <!-- svelte-ignore a11y_no_noninteractive_tabindex (keyboard access for a horizontally scrolling table) -->
        <div class="table-scroll" tabindex="0" role="region" aria-label="Validators leaderboard table">
          <table>
            <thead><tr><th scope="col">Rank</th><th scope="col">Index</th><th scope="col">Current Balance</th><th scope="col">Effective Balance</th></tr></thead>
            <tbody>
              {#each overview.leaderboard as validator, i}
                <tr>
                  <td>#{i + 1}</td>
                  <td><span class="validator-index"><Icon name="user" size={14}/><a href={'/validators/' + validator.index}>{validator.index}</a></span></td>
                  <td>{amount(validator.balance, data.currencySymbol)}</td>
                  <td>{amount(validator.effective_balance, data.currencySymbol)}</td>
                </tr>
              {:else}
                <tr><td colspan="4" class="empty">No indexed validators yet.</td></tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>
    </div>
  {/if}

  <div class="reference-links" id="resources">
    {#each resources as section}
      <section>
        <h2>{section.title}</h2>
        <ul>{#each section.links as link}<li><a href={link.href}>{link.title}</a></li>{/each}</ul>
      </section>
    {/each}
  </div>
</div>

</main>

<style>
  .hero { background: var(--wash); padding: 2rem 0 8rem; }
  .hero-content { width: calc(50% - 15px); overflow-wrap: anywhere; }
  h1 { font-size: 1.3125rem; }
  .hero p { margin: .25rem 0 1rem; color: var(--muted); font-size: .9375rem; }
  .middle { padding: 0 .2rem; }
  .dashboard { margin-top: -64px; position: relative; }
  .overview { display: grid; grid-template-columns: calc(33.3333% - 8px) calc(33.3333% + 16px) calc(33.3333% - 8px); padding: 16px; }
  .metric-column { padding: 0 24px; border-right: 1px solid var(--line); }
  .metric-column:first-child { padding-left: 0; }
  .metric-row { display: flex; justify-content: space-between; align-items: flex-start; gap: 5px; }
  .metric-row + .metric-row { margin-top: 1rem; border-top: 1px solid var(--line); padding-top: 1rem; }
  .metric-row :global(.metric:last-child) { text-align: right; }
  .chart-column { padding-left: 24px; min-width: 0; }
  .cap { font-size: .73rem; line-height: 1.4; letter-spacing: .032em; text-transform: uppercase; font-weight: 500; }
  .cap a { color: var(--muted); }
  .table-grid { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); align-items: start; gap: 30px; margin-top: 2rem; }
  .table-card { overflow: hidden; padding-bottom: 1rem; }
  .card-heading { display: flex; align-items: center; justify-content: space-between; padding: 14px 16px; min-height: 58px; gap: 12px; }
  .card-heading h2 { display: flex; align-items: center; gap: 5px; font-size: .9375rem; }
  .trophy { display: inline-flex; font-size: .94rem; }
  .view-all { display: inline-block; border: 1px solid transparent; border-radius: .25rem; padding: 4px 8px; background: color-mix(in srgb,var(--muted) 10%,var(--surface)); color: var(--muted); font-size: .75rem; white-space: nowrap; }
  .view-all:hover { color: var(--ink); background: var(--line); text-decoration: none; }
  table { width: 100%; border-collapse: collapse; text-align: left; font-size: .875rem; white-space: nowrap; }
  th, td { border-top: 1px solid var(--line); padding: .75rem; }
  th { background: var(--soft); color: var(--muted); text-transform: uppercase; font-size: .72rem; font-weight: 600; letter-spacing: .03125rem; }
  tbody tr:hover { background: var(--wash); }
  .age-toggle { padding: 0; border: 0; background: transparent; color: var(--link); text-transform: inherit; letter-spacing: inherit; }
  .age-toggle:hover { text-decoration: underline; }
  .quiet { color: var(--subtle); }
  .positive { color: var(--success); }
  .warning { color: var(--warning); }
  .validator-index { display: flex; align-items: center; gap: 5px; }
  .validator-index :global(svg) { color: var(--muted); }
  .empty { white-space: normal; color: var(--muted); padding: 1.4rem 1rem; }
  .reference-links { scroll-margin-top: 4rem; border-top: 1px solid var(--line); margin-top: 5rem; padding: 4rem 0 1rem; display: grid; grid-template-columns: repeat(3, 1fr); gap: 30px; }
  .reference-links h2 { font-size: 1rem; margin-bottom: 1rem; }
  .reference-links ul { list-style: none; margin: 0; padding: 0; }
  .reference-links li:not(:last-child) { padding-bottom: 1rem; }
  .reference-links a { color: var(--subtle); border-bottom: 1px dashed var(--subtle); }
  .reference-links a:hover { text-decoration: none; color: var(--link); border-color: currentColor; }
  .error-panel { padding: 1.25rem; }
  .error-panel h2 { font-size: 1.1rem; }
  .error-panel p { margin: .45rem 0 .8rem; color: var(--muted); }
  @media (min-width: 992px) and (max-width: 1199px) {
    .metric-column { padding-inline: 24px; }
  }
  @media (max-width: 1200px) { h1 { font-size: calc(1.25625rem + .075vw); } }
  @media (max-width: 991px) {
    .hero { padding: 2rem 0 10rem; }
    .hero-content { width: 100%; }
    .hero-search { width: 100%; }
    .overview { grid-template-columns: 1fr; }
    .metric-column { border: 0; padding-inline: 0; padding-bottom: 1rem; border-bottom: 1px solid var(--line); margin-bottom: 1rem; }
    .chart-column { padding-left: 0; }
    .table-grid { grid-template-columns: 1fr; gap: 1.5rem; margin-top: 2rem; }
  }
  @media (max-width: 767px) {
    .reference-links { grid-template-columns: 1fr; gap: 3rem; padding-bottom: 1.5rem; }
  }
  @media (max-width: 575px) {
    .hero { padding: 2rem 0 9.25rem; }
    .hero-search { display: none; }
    .hero p { margin-bottom: 0; }
    .dashboard { margin-top: -52px; }
    .table-grid { margin-top: 2rem; }
  }
</style>
