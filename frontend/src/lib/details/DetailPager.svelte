<script lang="ts">
  let { result, tab }: { result: { page: number; limit: number; total: number }; tab: string } = $props();
  const pages = $derived(Math.max(1, Math.ceil(result.total / result.limit)));
</script>

{#if pages > 1 || result.page > 1}
  <nav class="scan-pagination" aria-label="Pagination">
    {#if result.page > 1}<a href={'?tab=' + tab + '&page=' + Math.min(pages, result.page - 1)}>
        Previous
      </a>{/if}
    <span>Page {result.page} of {pages}</span>
    {#if result.page < pages}<a href={'?tab=' + tab + '&page=' + (result.page + 1)}>Next</a>{/if}
  </nav>
{/if}
