<script lang="ts">
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import type { PageData } from './$types';
  import { amount, fmt, pct, shortKey, utc, stateColor, statusText } from '$lib/display';
  import { useTimeFormat } from '$lib/lists/time-format.svelte';
  import { age, listHref } from '$lib/lists/display';
  import ListHeading from '$lib/lists/ListHeading.svelte';
  import ListSort from '$lib/lists/ListSort.svelte';
  import ListTable from '$lib/lists/ListTable.svelte';
  import Icon from '$lib/components/Icon.svelte';
  import '$lib/lists/list.css';

  let { data }: { data: PageData } = $props();
  const dateFormat = useTimeFormat();
  const statusNames: Record<string, string> = {
    proposed: 'Proposed Blocks',
    skipped: 'Skipped Blocks',
    forked: 'Forked Blocks',
    slashed: 'Slashed Validators',
  };
  const baseTitles = {
    blocks: 'Blocks',
    epochs: 'Epochs',
    validators: 'Validators',
    leaderboard: 'Validators – Balance Leaderboard',
  };
  const title = $derived(statusNames[data.status] || baseTitles[data.kind]);
  const isValidators = $derived(data.kind === 'validators');
  const time = $derived(data.mode === 'demo' && data.updated_at ? data.updated_at : data.asOf);
  const noun = $derived(data.kind === 'leaderboard' ? 'validators' : data.kind);
  const placeholder = $derived(
    data.kind === 'blocks'
      ? 'Search for slot / graffiti'
      : data.kind === 'epochs'
        ? 'Search for epoch number'
        : 'Search for public key / index',
  );
  const validatorSort = $derived(page.url.searchParams.get('sort') === 'balance' ? 'balance' : 'index');
  const order = $derived(
    page.url.searchParams.get('order') === 'asc'
      ? 'asc'
      : page.url.searchParams.get('order') === 'desc'
        ? 'desc'
        : isValidators && validatorSort === 'index'
          ? 'asc'
          : 'desc',
  );
  const showRank = $derived(
    data.kind === 'leaderboard' && !data.status && !page.url.searchParams.get('q')?.trim(),
  );
  const tabNames = {
    total: 'Overview',
    active: 'Active',
    pending: 'Pending',
    exited: 'Exited',
    slashed: 'Slashed',
  };
</script>

{#snippet timeHead()}<th>
    <button
      class="list-date-toggle"
      onclick={dateFormat.toggle}
      title={dateFormat.utc ? 'Show age' : 'Show UTC date and time'}
    >
      {dateFormat.utc ? 'DateTime (UTC)' : 'Age'}
    </button>
  </th>{/snippet}
{#snippet when(timestamp: string)}<td title={utc(timestamp) + ' UTC'}>
    {dateFormat.utc ? utc(timestamp) : age(timestamp, time)}
  </td>{/snippet}
{#snippet tabs()}
  {#if data.kind === 'validators'}
    {#each Object.entries(tabNames) as [key, label]}
      <a
        href={listHref(page.url, { status: key === 'total' ? null : key, page: 1 })}
        aria-current={(data.status || 'total') === key ? 'page' : undefined}
      >
        {label}{data.result.counts?.[key as keyof typeof tabNames] != null
          ? ' (' + fmt(data.result.counts[key as keyof typeof tabNames]) + ')'
          : ''}
      </a>
    {/each}
  {/if}
{/snippet}
{#snippet description()}
  {#if data.kind === 'blocks'}
    {#if data.epoch}Blocks indexed for epoch <a href={'/epochs/' + data.epoch}>{data.epoch}</a>.
    {:else if data.proposer}Blocks proposed by validator <a href={'/validators/' + data.proposer}>
        {data.proposer}
      </a>.
    {:else if data.status === 'forked'}Previously canonical blocks replaced during observed chain
      reorganizations.
    {:else if data.status === 'skipped'}Slots where the canonical chain advanced without a block proposal.
    {:else}Each slot is an opportunity to propose a block{data.seconds_per_slot
        ? ' and lasts ' + data.seconds_per_slot + ' seconds'
        : ''}. View the <a href="/scheduled">scheduled blocks</a>.{/if}
  {:else if data.kind === 'epochs'}An epoch spans {data.slots_per_epoch || 'a sequence of'}
    <a href="/blocks">slots</a> between beacon chain checkpoints.
  {:else if isValidators}Validators propose blocks, attest to the chain and earn consensus rewards.
  {:else}Validators ranked by current balance in the latest indexed snapshot.{/if}
{/snippet}
{#snippet blockFilter()}
  <select
    class="list-select"
    aria-label="Block status"
    onchange={(e) => goto(listHref(page.url, { status: e.currentTarget.value, page: 1 }))}
  >
    {#each [['', 'All blocks'], ['proposed', 'Proposed'], ['skipped', 'Skipped'], ['forked', 'Forked']] as [key, label]}<option
        value={key}
        selected={data.status === key}
      >
        {label}
      </option>{/each}
  </select>
{/snippet}
<svelte:head><title>{title} | {data.brandName}</title></svelte:head>
<main class="list-page">
  <ListHeading
    {title}
    crumb={data.kind === 'leaderboard' ? 'Validators Leaderboard' : title}
    symbol={isValidators ? 'validators' : data.kind === 'leaderboard' ? 'trophy' : undefined}
    tabs={isValidators ? tabs : undefined}
    {description}
    spacious={data.kind === 'blocks' || data.kind === 'leaderboard'}
  />
  <div class="container">
    <ListTable
      result={data.result}
      {noun}
      {placeholder}
      filters={data.kind === 'blocks' ? blockFilter : undefined}
      sizes={data.kind === 'blocks' ? [10, 15, 25, 32, 50, 100] : undefined}
    >
      <table class="list-grid">
        {#if data.kind === 'blocks'}
          <thead>
            <tr>
              <th>Epoch</th><ListSort label="Slot" direction={order} /><th>Pos</th><th>
                Status
              </th>{@render timeHead()}<th>Proposer</th><th>ParentRoot</th><th title="Attestations">
                Att
              </th><th title="Deposits">Dep</th><th title="Proposer / attester slashings">S-P/A</th><th
                title="Voluntary exits"
              >
                Exit
              </th><th>Graffiti UTF8</th>
            </tr>
          </thead>
          <tbody>
            {#each data.result.items as b}
              <tr>
                <td><a href={'/epochs/' + b.epoch}>{b.epoch}</a></td><td>
                  <a href={'/blocks/' + (b.status === 'forked' ? b.block_root : b.slot)}>{b.slot}</a>
                </td>
                <td>{b.position}{data.slots_per_epoch ? ' of ' + data.slots_per_epoch : ''}</td><td
                  class={stateColor(b.status)}
                >
                  {b.status}
                </td>
                {@render when(b.timestamp)}
                <td>
                  {#if b.proposer_index != null}<span class="list-user">
                      <Icon name="user" size={14} />
                    </span><a href={'/validators/' + b.proposer_index}>{b.proposer_index}</a>{:else}—{/if}
                </td>
                <td>
                  {#if b.parent_root}<a href={'/blocks/' + b.parent_root} title={b.parent_root}>
                      {b.parent_root.slice(0, 10)}…
                    </a>{:else}—{/if}
                </td>
                <td>{fmt(b.attestations)}</td><td>{fmt(b.deposits)}</td><td>
                  {fmt(b.proposer_slashings)} / {fmt(b.attester_slashings)}
                </td><td>{fmt(b.voluntary_exits)}</td>
                <td>
                  <span class="list-graffiti" title={b.graffiti_text || b.graffiti || undefined}>
                    {b.graffiti_text || '—'}
                  </span>
                </td>
              </tr>
            {:else}<tr>
                <td colspan="12" class="list-empty">No matching blocks in the indexed data.</td>
              </tr>{/each}
          </tbody>
        {:else if data.kind === 'epochs'}
          <thead>
            <tr>
              <ListSort label="Epoch" direction={order} />{@render timeHead()}<th>Proposed</th><th>
                Skip
              </th><th>Fork</th><th title="Attestations">Att</th><th title="Deposits">Dep</th><th
                title="Proposer / attester slashings"
              >
                S-P/A
              </th><th>Eligible {data.currencySymbol}</th><th>Voted {data.currencySymbol}</th><th>Final</th>
            </tr>
          </thead>
          <tbody>
            {#each data.result.items as e}
              <tr>
                <td><a href={'/epochs/' + e.epoch}>{e.epoch}</a></td>{@render when(e.timestamp)}
                <td>{fmt(e.proposed_blocks)}</td><td>{fmt(e.skipped_blocks)}</td><td>
                  {fmt(e.forked_blocks)}
                </td><td>{fmt(e.attestations)}</td><td>{fmt(e.deposits)}</td>
                <td>{fmt(e.proposer_slashings)} / {fmt(e.attester_slashings)}</td><td>
                  {amount(e.eligible_ether, data.currencySymbol)}
                </td>
                <td>
                  {amount(e.voted_ether, data.currencySymbol)}{e.participation_rate != null
                    ? ' (' + pct(e.participation_rate) + ')'
                    : ''}
                </td><td>{e.finalized == null ? '—' : e.finalized ? 'Yes' : 'No'}</td>
              </tr>
            {:else}<tr>
                <td colspan="11" class="list-empty">No matching epochs in the indexed data.</td>
              </tr>{/each}
          </tbody>
        {:else}
          <thead>
            <tr>
              {#if showRank}<th>Rank</th>{/if}
              {#if isValidators}<ListSort
                  label="Index"
                  sort="index"
                  direction={order}
                  active={validatorSort === 'index'}
                />{:else}<th>Index</th>{/if}<th>Public Key</th>
              {#if isValidators}<ListSort
                  label="Current Balance"
                  sort="balance"
                  direction={order}
                  first="desc"
                  active={validatorSort === 'balance'}
                />{:else}<th>Current Balance</th>{/if}<th>Eff. Balance</th><th>Status</th><th>
                Eligibility
              </th><th>Activation</th><th>Exit</th><th>Slashed</th>
            </tr>
          </thead>
          <tbody>
            {#each data.result.items as v, i}
              <tr>
                {#if showRank}<td>#{fmt((data.result.page - 1) * data.result.limit + i + 1)}</td>{/if}
                <td>
                  <span class="list-user"><Icon name="user" size={14} /></span><a
                    href={'/validators/' + v.index}
                  >
                    {v.index}
                  </a>
                </td><td><a href={'/validators/' + v.index} title={v.pubkey}>{shortKey(v.pubkey)}</a></td>
                <td>{amount(v.balance, data.currencySymbol)}</td><td>
                  {amount(v.effective_balance, data.currencySymbol)}
                </td><td class={stateColor(v.status)}>{statusText(v.status)}</td>
                <td>{fmt(v.activation_eligibility_epoch)}</td><td>{fmt(v.activation_epoch)}</td><td>
                  {fmt(v.exit_epoch)}
                </td><td>{v.slashed ? 'true' : 'false'}</td>
              </tr>
            {:else}<tr>
                <td colspan={showRank ? 10 : 9} class="list-empty">
                  No matching validators in the indexed snapshot.
                </td>
              </tr>{/each}
          </tbody>
        {/if}
      </table>
    </ListTable>
  </div>
</main>
