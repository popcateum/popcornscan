<script lang="ts">
  import Icon from './Icon.svelte';
  let { src, size }: { src?: string | null; size: number } = $props();
</script>

{#if src}
  <img {src} alt="" width={size} height={size} />
{:else}
  <Icon name="eth" {size} />
{/if}

<style>
  img { object-fit: contain; flex: none; }
</style>
