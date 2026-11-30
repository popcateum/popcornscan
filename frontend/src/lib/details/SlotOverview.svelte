<script lang="ts">
  import type { Block, Validator } from '$lib/types';
  import { dateUTC } from './presentation';
  import { age } from '$lib/lists/display';
  import { shortKey, fmt } from '$lib/display';
  import Row from './DetailRow.svelte';
  let {
    b,
    proposer,
    firstSlot,
    head,
    finalizedSlot,
    now
  }: {
    b: Block;
    proposer: Validator | null;
    firstSlot: number | null;
    head: number | null;
    finalizedSlot: number | null;
    now: string;
  } = $props();
  const emptyRoot = /^0x0+$/i;
</script>

<article class="scan-sheet">
  <dl>
    <Row label="Slot Number" hint="The slot counts time intervals from genesis. Each slot gives one validator a turn to propose a block.">
      <div class="scan-slot-head">
        <div>
          <strong>{b.slot}</strong>
          <span class="scan-arrows">
            {#if firstSlot != null && b.slot > firstSlot}<a
                aria-label="Previous slot"
                title="Previous slot"
                href={'/blocks/' + (b.slot - 1)}
              >
                ‹
              </a>{:else}<span aria-hidden="true">‹</span>{/if}
            {#if head != null && b.slot < head}<a
                aria-label="Next slot"
                title="Next slot"
                href={'/blocks/' + (b.slot + 1)}
              >
                ›
              </a>{:else}<span aria-hidden="true">›</span>{/if}
          </span>
        </div>
        {#if b.status === 'forked'}<span class="scan-badge warn">Forked</span>
        {:else if finalizedSlot != null}<span
            class:yes={b.slot <= finalizedSlot}
            class:warn={b.slot > finalizedSlot}
            class="scan-badge"
          >
            {b.slot <= finalizedSlot ? 'Finalized' : 'Pending Finalization'}
          </span>{/if}
      </div>
    </Row>
    <Row label="Epoch Number" hint="The epoch that contains this slot. Each epoch groups a fixed number of consecutive slots.">
      <a href={'/epochs/' + b.epoch}>{b.epoch}</a>
    </Row>
    <Row label="Status" hint="Proposed means the block is on the canonical chain. Skipped means the slot has no canonical block. Forked marks a block on another branch.">
      <span class:scan-good={b.status === 'proposed'} class:scan-warn={b.status !== 'proposed'}>
        {b.status}
      </span>
    </Row>
    <Row label="Age" hint="Time elapsed since this slot began, followed by its start time in UTC.">
      <span class="scan-clock" aria-hidden="true">◷</span>{age(b.timestamp, now)} ({dateUTC(b.timestamp)})
    </Row>
    <Row label="Proposer" hint="The index and signing public key of the validator that proposed this block.">
      {#if b.proposer_index != null}
        {#if proposer}<a href={'/validators/' + b.proposer_index}>{b.proposer_index}</a> (<a
            title={proposer.pubkey}
            href={'/validators/' + proposer.pubkey}
          >
            {shortKey(proposer.pubkey)}
          </a>){:else}{b.proposer_index}{/if}
      {:else}—{/if}
    </Row>
  </dl>
  {#if b.status === 'skipped'}<p class="scan-note">No block was proposed in this slot.</p>
  {:else}
    <dl>
      <Row label="BlockRoot Hash" hint="The hash tree root that identifies this beacon block. It is calculated from the block message before signing.">
        {b.block_root ?? '—'}
      </Row>
      <Row label="ParentRoot Hash" hint="The hash tree root of the parent beacon block. Its slot can be earlier than the previous slot if any slots were skipped.">
        {#if b.parent_root && b.slot > 0 && b.slot !== firstSlot && !emptyRoot.test(b.parent_root)}<a
            href={'/blocks/' + b.parent_root}
          >
            {b.parent_root}
          </a>{:else}{b.parent_root ?? '—'}{/if}
      </Row>
      <Row label="State Root" hint="The hash tree root of the beacon chain state after processing this block.">{b.state_root ?? '—'}</Row>
    </dl>
    {#if b.randao_reveal}<dl>
        <Row label="Randao Reveal" hint="The proposer signs the epoch number to contribute to the chain's random selection of validators for future duties.">
          {b.randao_reveal}
        </Row>
      </dl>{/if}
    {#if b.graffiti}<dl>
        <Row label="Graffiti" hint="A 32-byte field the proposer can use for a message. Readable text appears above the raw hexadecimal value.">
          <div class="scan-graffiti">
            {#if b.graffiti_text}<a href={'/blocks?q=' + encodeURIComponent(b.graffiti_text)}>
                {b.graffiti_text}
              </a>{:else}—{/if}
          </div>
          (Hex: {b.graffiti})
        </Row>
      </dl>{/if}
    {#if b.eth1_block_hash || b.eth1_deposit_root || b.eth1_deposit_count != null}
      <dl>
        <Row
          label="Eth_1 Block Hash"
          hint="The hash of the execution block referenced by this beacon block's deposit vote."
        >
          {b.eth1_block_hash ?? '—'}
        </Row>
        <Row label="Eth_1 Deposit Root" hint="The Merkle root summarizing the deposit contract entries at the execution block referenced by this vote.">
          {b.eth1_deposit_root ?? '—'}
        </Row>
        <Row label="Eth_1 Deposit Count" hint="The cumulative number of deposit contract entries at the execution block referenced by this vote.">
          {fmt(b.eth1_deposit_count)}
        </Row>
      </dl>
    {/if}
    {#if b.signature}<dl>
        <Row label="Signature" hint="The proposer's BLS signature. It can be checked against the proposer's public key to verify who signed the block.">{b.signature}</Row>
      </dl>{/if}
    <dl>
      {#if b.proposer_slashings != null || b.attester_slashings != null}
        <Row label="Slashing P/A" hint="Counts of operations reporting slashable behavior by proposers (P) and attesters (A) in this block.">
          {fmt(b.proposer_slashings)} proposer slashings / {fmt(b.attester_slashings)} attester slashings
        </Row>
      {/if}
      <Row label="Attestations" hint="The number of attestations included in this block. One attestation can carry votes from several validators.">
        {fmt(b.attestations)}
      </Row>
    </dl>
    {#if b.execution_block_number != null || b.execution_block_hash}
      <dl>
        <Row label="Execution Block Number" hint="The height of the execution-layer block carried by this beacon block.">
          {b.execution_block_number ?? '—'}
        </Row>
        <Row label="Execution Block Hash" hint="The hash that identifies the execution-layer block carried by this beacon block.">
          {b.execution_block_hash ?? '—'}
        </Row>
        <Row label="Execution Transactions" hint="The number of execution-layer transactions carried by this beacon block.">
          {fmt(b.transactions)}
        </Row>
      </dl>
    {/if}
  {/if}
</article>
