<script lang="ts">
  import type { Epoch } from '$lib/types';
  import { coins, dateUTC } from './presentation';
  import { age } from '$lib/lists/display';
  import { fmt, pct } from '$lib/display';
  import Row from './DetailRow.svelte';
  import Cube from './EpochCube.svelte';
  let {
    e,
    firstSlot,
    head,
    now,
    ticker
  }: { e: Epoch; firstSlot: number | null; head: number | null; now: string; ticker: string } = $props();
  const canPrev = $derived(e.epoch > 0 && firstSlot != null && e.start_slot > firstSlot);
  const canNext = $derived(head != null && e.end_slot < head);
</script>

<article class="scan-sheet scan-epoch-sheet">
  <div class="scan-epoch-rail">
    {#if canPrev}<a href={'/epochs/' + (e.epoch - 1)} title="Previous Epoch">
        <span class="scan-cube"><Cube /></span>{e.epoch - 1}
      </a>
    {:else}<span class="scan-rail-end">
        <span class="scan-cube"><Cube /></span>{e.epoch === 0 ? 'Genesis' : 'First indexed'}
      </span>{/if}
    <div class="scan-epoch-current">
      <span class="scan-cube large"><Cube size={22} /></span><strong>{e.epoch}</strong><span>Epoch</span>
    </div>
    {#if canNext}<a href={'/epochs/' + (e.epoch + 1)} title="Next Epoch">
        <span class="scan-cube"><Cube /></span>{e.epoch + 1}
      </a>
    {:else}<span class="scan-rail-end"><span class="scan-cube"><Cube /></span>Processing…</span>{/if}
  </div>
  <dl>
    <Row label="Epoch Number" hint="Epochs count groups of consecutive slots from genesis, starting at zero."><strong>{e.epoch}</strong></Row>
    <Row label="Finalized" hint="Yes means the node has finalized the checkpoint for this epoch or a later one.">
      <span class:scan-good={e.finalized} class:scan-warn={e.finalized === false}>
        {e.finalized == null ? '—' : e.finalized ? 'Yes' : 'No'}
      </span>
    </Row>
    <Row label="Age" hint="Time elapsed since the first slot of this epoch began, followed by its start time in UTC.">
      <span class="scan-clock" aria-hidden="true">◷</span>{age(e.timestamp, now)} ({dateUTC(e.timestamp)})
    </Row>
    <Row label="Blocks" hint="Counts of canonical blocks, skipped slots and observed forked blocks indexed for this epoch.">
      <div class="scan-chips">
        <a href={'/blocks?epoch=' + e.epoch + '&status=proposed'}>{e.proposed_blocks} Proposed Blocks</a>
        {#if e.skipped_blocks}<a href={'/blocks?epoch=' + e.epoch + '&status=skipped'}>
            {e.skipped_blocks} Skipped Blocks
          </a>{/if}
        {#if e.forked_blocks}<a href={'/blocks?epoch=' + e.epoch + '&status=forked'}>
            {e.forked_blocks} Forked Blocks
          </a>{/if}
      </div>
    </Row>
    <Row label="Attestations" hint="The number of attestations included in indexed canonical blocks during this epoch. One attestation can carry several validators' votes.">
      {fmt(e.attestations)}
    </Row>
  </dl>
  <dl>
    <Row label="Participation Rate" hint="The percentage of eligible stake that voted for the correct target checkpoint. It appears once finalized vote totals are indexed.">
      {pct(e.participation_rate)}
    </Row>
    <Row label={'Voted ' + ticker} hint="The combined effective balance of validators whose votes matched this epoch's target checkpoint.">
      {coins(e.voted_ether, ticker)}
    </Row>
    <Row label={'Eligible ' + ticker} hint="The combined effective balance of validators eligible to vote in this epoch. This is the denominator of the participation rate.">
      {coins(e.eligible_ether, ticker)}
    </Row>
  </dl>
  <dl>
    <Row label="Slashing P/A" hint="Counts of proposer (P) and attester (A) slashing operations included in indexed canonical blocks during this epoch.">
      {fmt(e.proposer_slashings)} / {fmt(e.attester_slashings)}
    </Row>
    <Row label="Deposits" hint="The number of deposits and deposit requests included in indexed canonical blocks during this epoch.">
      {fmt(e.deposits)}
    </Row>
    <Row label="Voluntary Exits" hint="The number of signed voluntary exit messages included in indexed canonical blocks during this epoch.">
      {fmt(e.voluntary_exits)}
    </Row>
  </dl>
</article>
