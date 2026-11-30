<script lang="ts">
  import type { PageData } from './$types';
  let { data }: { data: PageData } = $props();
  const metrics = $derived([
    { title: 'Pending proposals', value: data.dashboard.settingsProposals, url: '/admin/proposals' },
    { title: 'Active agents', value: data.dashboard.activeAgents, url: '/admin/ai' },
    { title: 'Administrators', value: data.dashboard.admins, url: '/admin/team' }
  ]);
</script>

<svelte:head><title>Administration overview | {data.brandName}</title></svelte:head>
<div class="adm-page-head"><h1>Overview</h1><span class="adm-badge">{data.network}</span></div>
<div class="adm-stats">
  {#each metrics as metric}
    <div class="adm-card adm-stat">
      <span>{metric.title}</span><strong>{metric.value}</strong>
      {#if data.staff?.role === 'owner' || (data.staff?.role === 'reviewer' && metric.url === '/admin/proposals')}<a href={metric.url}>View {metric.title.toLowerCase()} →</a>{/if}
    </div>
  {/each}
</div>
<section class="adm-card">
  <h2>Beacon indexer</h2>
  <dl class="adm-dl">
    <dt>Mode</dt><dd>{data.mode ?? 'Unavailable'}</dd>
    <dt>Indexed slot</dt><dd>{data.current_slot?.toLocaleString('en-US') ?? '—'}</dd>
    <dt>Current epoch</dt><dd>{data.current_epoch?.toLocaleString('en-US') ?? '—'}</dd>
    <dt>Finalized slot</dt><dd>{data.finalized_slot?.toLocaleString('en-US') ?? '—'}</dd>
  </dl>
  {#if data.staff?.role === 'owner'}<a href="/admin/settings">Manage RPC endpoints →</a>{/if}
</section>
