<script lang="ts">
  export let label: string;
  export let value: number | string | null | undefined;
  export let href = '';
  export let note = '';
  export let compact = false;
</script>

<div class="metric">
  <div class="label">{label}</div>
  <div class="value" class:compact>
    {#if href && value != null}<a {href}>{value}{#if note} <span>{note}</span>{/if}</a>
    {:else}{value ?? '—'}{/if}
  </div>
</div>

<style>
  .label { font-size: .73rem; line-height: 1.4; font-weight: 500; letter-spacing: .032em; color: var(--muted); text-transform: uppercase; }
  .value { font-size: 1.15rem; line-height: 1.4; margin-top: .25rem; color: var(--ink); }
  .value.compact { font-size: 1rem; }
  .value a { color: inherit; }
  .value span { margin-left: .15em; font-size: .9375rem; color: var(--muted); white-space: nowrap; }
</style>
