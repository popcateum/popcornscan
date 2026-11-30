<script lang="ts">
  import { invalidateAll } from '$app/navigation';
  import { formatDate, runAdmin } from '$lib/admin/client';
  import type { PageData } from './$types';
  import '$lib/admin/settings.css';

  let { data }: { data: PageData } = $props();
  const s = $derived(data.settings);
  const live = $derived(s.runtime.indexed.mode === 'live');
  let alias = $state(''), address = $state(''), rpc = $state('');
  let busy = $state(false), failed = $state(false), notice = $state('');
  $effect(() => { rpc = s.runtime.desired.rpc; });

  async function submit(operation: 'register_rpc' | 'test_rpc' | 'update_indexer') {
    if (busy) return;
    busy = true;
    notice = '';
    failed = false;
    try {
      if (operation === 'register_rpc') {
        const name = alias.trim();
        await runAdmin(operation, { alias: name, url: address.trim() });
        address = '';
        alias = '';
        await invalidateAll();
        rpc = name;
        notice = 'Registered ' + name + '. Select Apply endpoint to use it for indexing.';
      } else if (operation === 'test_rpc') {
        const result = await runAdmin<{ rpc: string; height: number; genesis: string }>(operation, { rpc });
        notice = 'Connected to ' + result.rpc + ' at slot ' + result.height.toLocaleString('en-US') + '.';
      } else {
        const { revision } = await runAdmin<{ revision: number }>(operation, {
          expectedRevision: s.runtime.desired.revision, rpc
        });
        await invalidateAll();
        notice = 'Saved RPC configuration revision ' + revision + '.';
      }
    } catch (error) {
      failed = true;
      notice = error instanceof Error ? error.message : 'The request could not be completed.';
    } finally {
      busy = false;
    }
  }
</script>

<svelte:head><title>Network &amp; RPC | {data.brandName}</title></svelte:head>
<div class="settings-stack">
  <h1 class="settings-heading">Network &amp; RPC</h1>
  {#if notice}<p class="settings-msg" class:error={failed} role="status">{notice}</p>{/if}
  <section class="settings-box">
    <h2>Beacon indexer</h2>
    <dl class="adm-dl">
      <dt>Network</dt><dd>{data.network}</dd>
      <dt>Indexed slot</dt><dd>{s.runtime.indexed.height?.toLocaleString('en-US') ?? '—'}</dd>
      <dt>First indexed slot</dt><dd>{s.runtime.indexed.first?.toLocaleString('en-US') ?? '—'}</dd>
      <dt>Genesis</dt><dd><code>{s.runtime.indexed.genesis ?? 'Unavailable'}</code></dd>
    </dl>
    {#if !live}<p class="settings-hint">RPC configuration is available in live indexing mode.</p>{/if}
    <form onsubmit={(e) => { e.preventDefault(); void submit('update_indexer'); }}>
      <label class="field">Beacon RPC endpoint
        <select required bind:value={rpc} disabled={busy || !live || !s.rpcCandidates.length}>
          {#each s.rpcCandidates as name}<option value={name}>{name}</option>{:else}<option value="">No endpoints configured</option>{/each}
        </select>
      </label>
      <div class="settings-actions">
        <button class="settings-save" disabled={busy || !live || !rpc}>Apply endpoint</button>
        <button type="button" class="settings-secondary" disabled={busy || !live || !rpc} onclick={() => submit('test_rpc')}>Test connection</button>
      </div>
    </form>
  </section>
  <section class="settings-box">
    <h2>Register a beacon endpoint</h2>
    <form onsubmit={(e) => { e.preventDefault(); void submit('register_rpc'); }}>
      <div class="settings-grid">
        <label class="field">Endpoint alias
          <input required maxlength="48" pattern={/[a-z][a-z0-9_\-]{0,47}/.source} title="Start with a lowercase letter and use lowercase letters, digits, underscores or hyphens." placeholder="local-beacon" bind:value={alias} disabled={!live || busy} />
        </label>
        <label class="field">Beacon REST URL
          <input type="url" required maxlength="2048" placeholder="http://host.docker.internal:13500"
            bind:value={address} autocomplete="off" spellcheck={false} disabled={!live || busy} />
        </label>
      </div>
      <p class="settings-hint">Use an address reachable from the indexer. For a node on the Docker host, use host.docker.internal.</p>
      <button class="settings-secondary" disabled={busy || !live}>Register endpoint</button>
    </form>
  </section>
  <section class="settings-box">
    <div class="settings-row"><h2>Applied configuration</h2><button class="settings-secondary" onclick={() => invalidateAll()}>Refresh</button></div>
    <p class="settings-hint">Requested revision {s.runtime.desired.revision} · {s.runtime.desired.rpc}</p>
    <div class="settings-scroll">
      <table class="settings-table">
        <thead><tr><th>Service</th><th>Revision</th><th>Endpoint</th><th>Status</th><th>Last seen</th></tr></thead>
        <tbody>
          {#each s.runtime.services as row}
            <tr><td>{row.service}</td><td>{row.revision}</td><td>{row.rpc}</td><td>{row.error ? 'Failed' : !row.online ? 'Offline' : row.revision === s.runtime.desired.revision ? 'Applied' : 'Pending'}</td><td>{formatDate(row.lastSeen)}</td></tr>
            {#if row.error}<tr><td colspan="5">{row.error}</td></tr>{/if}
          {:else}<tr><td colspan="5">Waiting for the indexer to report its configuration.</td></tr>{/each}
        </tbody>
      </table>
    </div>
  </section>
</div>
