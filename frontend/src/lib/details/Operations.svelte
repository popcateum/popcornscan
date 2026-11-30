<script lang="ts">
  let { rows, title }: { rows: unknown[]; title: string } = $props();
  function map(value: unknown): Record<string, unknown> {
    return value && typeof value === 'object' ? (value as Record<string, unknown>) : {};
  }
  function summary(value: unknown) {
    const row = map(value);
    if (row.message) {
      const m = map(row.message);
      return 'Validator ' + m.validator_index + ' · Epoch ' + m.epoch;
    }
    if (row.signed_header_1) {
      const m = map(map(row.signed_header_1).message);
      return 'Proposer ' + m.proposer_index + ' · Slot ' + m.slot;
    }
    const first = map(row.attestation_1).attesting_indices;
    const second = map(row.attestation_2).attesting_indices;
    if (Array.isArray(first) && Array.isArray(second)) {
      const right = new Set(second);
      const validators = first.filter((index) => right.has(index));
      return 'Overlapping validator indices · ' + validators.join(', ');
    }
    return 'Consensus operation';
  }
</script>

<section class="scan-sheet scan-operations">
  <h2>{title}</h2>
  {#each rows as row, i}<details>
      <summary><strong>#{i + 1}</strong> {summary(row)}</summary>
      <pre>{JSON.stringify(row, null, 2)}</pre>
    </details>{/each}
</section>
