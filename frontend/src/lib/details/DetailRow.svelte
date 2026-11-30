<script lang="ts">
  import type { Snippet } from 'svelte';
  import FieldHelp from './FieldHelp.svelte';
  let { label, hint, children }: { label: string; hint: string; children: Snippet } = $props();
</script>

<div class="scan-detail-row">
  <dt><FieldHelp {label} {hint} />{label}</dt>
  <dd>{@render children()}</dd>
</div>
