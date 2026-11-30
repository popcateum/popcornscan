<script lang="ts">
  import type { Validator } from '$lib/types';
  import { coins, dateUTC } from './presentation';
  import Row from './DetailRow.svelte';
  import { statusText } from '$lib/display';
  let {
    v,
    ticker,
    genesis,
    epochLength,
    slotDuration,
    firstSlot,
    head
  }: {
    v: Validator;
    ticker: string;
    genesis: number | null;
    epochLength: number | null;
    slotDuration: number | null;
    firstSlot: number | null;
    head: number | null;
  } = $props();
  function epochDate(epoch: number) {
    if (genesis == null || !epochLength || !slotDuration) return null;
    const day = new Date((genesis + epoch * epochLength * slotDuration) * 1000);
    return Number.isFinite(day.getTime()) ? dateUTC(day.toISOString()) : null;
  }
  function hasEpoch(epoch: number) {
    return (
      epochLength != null &&
      head != null &&
      firstSlot != null &&
      epoch >= Math.floor(firstSlot / epochLength) &&
      epoch <= Math.floor(head / epochLength)
    );
  }
</script>

{#snippet epochValue(epoch: number | null | undefined, fallback: string)}
  {#if epoch != null}{#if hasEpoch(epoch)}<a href={'/epochs/' + epoch}>{epoch}</a>{:else}{epoch}{/if}
    {#if epochDate(epoch)}<span class="scan-muted">({epochDate(epoch)})</span>{/if}{:else}{fallback}{/if}
{/snippet}
<article class="scan-sheet">
  <dl>
    <Row label="Index" hint="The permanent number assigned to this validator when its public key was added to the beacon chain registry."><strong>{v.index}</strong></Row>
    <Row label="Balance Snapshot" hint="The validator's actual balance at the most recent finalized state indexed by the explorer.">
      {coins(v.balance, ticker)}
    </Row>
    <Row label="Effective Balance" hint="The amount of stake the protocol uses to weight this validator's votes and calculate rewards and penalties.">
      {coins(v.effective_balance, ticker)}
    </Row>
    <Row
      label="Deposits Received"
      hint="The total deposited for this public key in indexed canonical blocks after genesis."
    >
      {coins(v.deposits_amount, ticker)} <span class="scan-muted">in indexed deposits</span>
    </Row>
    <Row label="Status" hint="The validator's stage in the registry at the indexed snapshot, such as pending activation, active or exited.">
      <span
        class:scan-good={v.status.startsWith('active_') && !v.slashed}
        class:scan-warn={v.slashed}
        class="scan-cap"
      >
        {statusText(v.status)}
      </span>
    </Row>
  </dl>
  <dl>
    <Row
      label="Eligible Epoch"
      hint="The first epoch in which this validator qualified to enter the activation queue."
    >
      {@render epochValue(v.activation_eligibility_epoch, '—')}
    </Row>
    <Row label="Activation Epoch" hint="The first epoch in which this validator can perform consensus duties. Pending means it is waiting for an activation epoch.">
      {@render epochValue(v.activation_epoch, 'Pending')}
    </Row>
    <Row label="Exit Epoch" hint="The first epoch in which this validator is inactive after exiting. Unscheduled means it has yet to receive an exit epoch.">
      {@render epochValue(v.exit_epoch, 'Unscheduled')}
    </Row>
  </dl>
  <dl>
    <Row label="Slashed" hint="Yes means the protocol recorded a slashing against this validator for a consensus violation, such as signing conflicting votes.">
      {v.slashed ? 'Yes' : 'No'}
    </Row>
    <Row label="Withdrawal Credentials" hint="The credential that determines how funds can be withdrawn. Its prefix identifies the withdrawal credential type.">
      {v.withdrawal_credentials ?? '—'}
    </Row>
  </dl>
</article>
