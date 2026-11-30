<script lang="ts">
  import type { PageData } from './$types';
  import { fmt } from '$lib/display';
  import { coins, dateUTC } from '$lib/details/presentation';
  import SlotOverview from '$lib/details/SlotOverview.svelte';
  import EpochOverview from '$lib/details/EpochOverview.svelte';
  import ValidatorOverview from '$lib/details/ValidatorOverview.svelte';
  import DepositTable from '$lib/details/DepositTable.svelte';
  import DetailPager from '$lib/details/DetailPager.svelte';
  import Operations from '$lib/details/Operations.svelte';
  import Row from '$lib/details/DetailRow.svelte';
  import BlocksTable from '$lib/BlocksTable.svelte';
  import '$lib/explorer.css';
  import '$lib/details/details.css';

  let { data }: { data: PageData } = $props();
  const label = $derived(data.kind === 'block' ? 'Block' : data.kind === 'epoch' ? 'Epoch' : 'Validator');
  const id = $derived(
    data.kind === 'block' ? data.record.slot : data.kind === 'epoch' ? data.record.epoch : data.record.index
  );
  const tabs = $derived(
    data.kind === 'block'
      ? data.tabs
      : data.kind === 'validator'
        ? [
            { key: 'overview', name: 'Overview' },
            { key: 'proposals', name: 'Proposals (' + fmt(data.proposals.total) + ')' },
            { key: 'deposits', name: 'Deposits (' + fmt(data.deposits.total) + ')' },
            { key: 'stats', name: 'Stats' }
          ]
        : []
  );
  let copied = $state('');
  async function copy(key: string) {
    try {
      await navigator.clipboard.writeText(key);
      copied = 'Copied';
    } catch {
      copied = 'Select the public key to copy it.';
    }
    setTimeout(() => (copied = ''), 1800);
  }
</script>

<svelte:head><title>{label} {id} | {data.brandName}</title></svelte:head>
<main class="scan-detail">
  <section
    class="scan-heading"
    class:scan-epoch-heading={data.kind === 'epoch'}
    aria-label={label + ' details'}
  >
    <div class="container">
      <div class="scan-head-inner">
        <div class="scan-head-row">
          <div class="scan-head-label">
            {#if data.kind === 'block'}<h1>Block at Slot Number <span>{id}</span></h1>
            {:else if data.kind === 'epoch'}<h1>Epoch Details</h1>
            {:else}<h1>Validator Information (Index #{id})</h1>
              <div class="scan-pubkey">
                {data.record.pubkey}
                <button
                  class="scan-copy"
                  type="button"
                  title="Copy Public Key"
                  aria-label="Copy public key"
                  onclick={() => copy(data.record.pubkey)}
                >
                  <svg
                    viewBox="0 0 20 20"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.6"
                    aria-hidden="true"
                  >
                    <rect x="7" y="7" width="9" height="10" rx="1" /><path d="M5 13H4V3h9v2" />
                  </svg>
                </button><span aria-live="polite">{copied}</span>
              </div>
            {/if}
          </div>
          <nav class="scan-breadcrumb" aria-label="Breadcrumb">
            <a href="/">Home</a>
            {#if data.kind === 'block'}<span>/</span><a href="/blocks">
                Slots
              </a>{:else if data.kind === 'validator'}<span>/</span><a href="/validators">Validators</a>{/if}
            <span>/</span><span aria-current="page">{label} Details</span>
          </nav>
        </div>
        {#if tabs.length}<nav class="scan-tabs" aria-label={label + ' views'}>
            {#each tabs as t}<a
                class:selected={data.tab === t.key}
                aria-current={data.tab === t.key ? 'page' : undefined}
                href={t.key === 'overview' ? '?' : '?tab=' + t.key}
              >
                {t.name}
              </a>{/each}
          </nav>{/if}
      </div>
    </div>
  </section>
  <div class="container scan-detail-content">
    {#if data.kind === 'epoch'}
      <EpochOverview
        e={data.record}
        firstSlot={data.firstSlot}
        head={data.head}
        now={data.now}
        ticker={data.currencySymbol}
      />
    {:else if data.kind === 'block'}
      {#if data.tab === 'deposits' && data.deposits}<section class="scan-sheet scan-table-sheet">
          <h2>Deposits</h2>
          <DepositTable result={data.deposits} ticker={data.currencySymbol} tab="deposits" />
        </section>
      {:else if data.tab === 'exits'}<Operations
          rows={data.record.voluntary_exit_records ?? []}
          title="Voluntary Exits"
        />
      {:else if data.tab === 'proposer-slashings'}<Operations
          rows={data.record.proposer_slashing_records ?? []}
          title="Proposer Slashings"
        />
      {:else if data.tab === 'attester-slashings'}<Operations
          rows={data.record.attester_slashing_records ?? []}
          title="Attester Slashings"
        />
      {:else}<SlotOverview
          b={data.record}
          proposer={data.proposer}
          firstSlot={data.firstSlot}
          head={data.head}
          finalizedSlot={data.finalizedSlot}
          now={data.now}
        />{/if}
    {:else}
      {#if data.tab === 'proposals'}
        <section class="scan-sheet scan-table-sheet explorer">
          <h2>Blocks Proposed <span>{fmt(data.proposals.total)}</span></h2>
          <BlocksTable rows={data.proposals.items} /><DetailPager result={data.proposals} tab="proposals" />
        </section>
      {:else if data.tab === 'deposits'}
        <section class="scan-sheet scan-table-sheet">
          <h2>Beacon Chain Deposits</h2>
          <DepositTable result={data.deposits} ticker={data.currencySymbol} tab="deposits" />
        </section>
      {:else if data.tab === 'stats'}
        <section class="scan-sheet">
          <dl>
            <Row
              label="Blocks Proposed"
              hint="The number of indexed canonical blocks this validator has proposed."
            >
              <a href="?tab=proposals">{fmt(data.proposals.total)}</a>
            </Row>
            <Row label="Latest Proposal" hint="The slot and UTC time of the most recent canonical block this explorer has indexed from this validator.">
              {#if data.proposals.items[0]}<a href={'/blocks/' + data.proposals.items[0].slot}>
                  {data.proposals.items[0].slot}
                </a>
                ({dateUTC(data.proposals.items[0].timestamp)}){:else}—{/if}
            </Row>
            <Row label="Indexed Deposits" hint="The number of deposits and deposit requests found for this validator's public key in indexed canonical blocks.">
              <a href="?tab=deposits">{fmt(data.deposits.total)}</a>
            </Row>
            <Row label="Balance Snapshot" hint="The validator's actual balance at the most recent finalized state indexed by the explorer.">
              {coins(data.record.balance, data.currencySymbol)}
            </Row>
          </dl>
        </section>
      {:else}<ValidatorOverview
          v={data.record}
          ticker={data.currencySymbol}
          genesis={data.genesis}
          epochLength={data.epochLength}
          slotDuration={data.slotDuration}
          firstSlot={data.firstSlot}
          head={data.head}
        />{/if}
    {/if}
  </div>
</main>
