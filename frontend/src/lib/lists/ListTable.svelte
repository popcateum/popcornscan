<script lang="ts">
  import { page } from '$app/state';
  import { goto } from '$app/navigation';
  import { onDestroy, type Snippet } from 'svelte';
  import { fmt } from '$lib/display';
  import { listHref } from './display';

  let {
    result,
    noun,
    placeholder,
    children,
    filters,
    sizes = [10, 15, 25, 50, 100],
  }: {
    result: { total: number; page: number; limit: number };
    noun: string;
    placeholder: string;
    children: Snippet;
    filters?: Snippet;
    sizes?: number[];
  } = $props();

  const last = $derived(Math.max(1, Math.ceil(result.total / result.limit)));
  const firstItem = $derived(result.total && result.page <= last ? (result.page - 1) * result.limit + 1 : 0);
  const endItem = $derived(firstItem ? Math.min(result.page * result.limit, result.total) : 0);
  const term = $derived(page.url.searchParams.get('q') || '');
  const kept = (exclude: string[]) => [...page.url.searchParams].filter(([key]) => !exclude.includes(key));
  let timer: ReturnType<typeof setTimeout>;
  onDestroy(() => clearTimeout(timer));
  function search(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const current = page.url;
    clearTimeout(timer);
    timer = setTimeout(() => {
      if (page.url.href === current.href && input.value.trim() !== term) {
        void goto(listHref(current, { q: input.value.trim(), page: 1 }), {
          keepFocus: true,
          noScroll: true,
          replaceState: true,
        });
      }
    }, 400);
  }
</script>

<section class="list-card">
  <div class="list-toolbar">
    <p class="list-count">Showing {fmt(firstItem)} to {fmt(endItem)} of {fmt(result.total)} {noun} found</p>
    <div class="list-tools">
      {#if filters}{@render filters()}{/if}
      <form method="get" action={page.url.pathname} role="search" onsubmit={() => clearTimeout(timer)}>
        {#each kept(['q', 'page']) as [key, value]}<input type="hidden" name={key} {value} />{/each}
        <input
          type="search"
          class="list-search"
          name="q"
          value={term}
          {placeholder}
          aria-label={placeholder}
          maxlength="120"
          oninput={search}
        />
      </form>
    </div>
  </div>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex (Scrollable data tables allow keyboard scrolling.) -->
  <div class="list-scroll" role="region" aria-label={noun + ' table'} tabindex="0">{@render children()}</div>
  <div class="list-footer">
    <form class="list-length" action={page.url.pathname} method="get">
      {#each kept(['limit', 'page']) as [key, value]}<input type="hidden" name={key} {value} />{/each}
      <label>
        Show <select
          name="limit"
          aria-label="Entries per page"
          onchange={(e) => e.currentTarget.form?.requestSubmit()}
        >
          {#each [...new Set([...sizes, result.limit])].sort((a, b) => a - b) as size}<option
              value={size}
              selected={result.limit === size}
            >
              {size}
            </option>{/each}
        </select> entries
      </label>
      <noscript><button>Apply</button></noscript>
    </form>
    <nav class="list-pages" aria-label="Pagination">
      {#if result.page > 1}
        <a href={listHref(page.url, { page: 1 })}>First</a>
        <a
          aria-label="Previous page"
          rel="prev"
          href={listHref(page.url, { page: Math.min(last, result.page - 1) })}
        >
          ‹
        </a>
      {:else}<span class="disabled">First</span><span class="disabled" aria-label="Previous page">
          ‹
        </span>{/if}
      <form action={page.url.pathname} method="get" class="list-page-form">
        {#each kept(['page']) as [key, value]}<input type="hidden" name={key} {value} />{/each}
        <input type="number" name="page" aria-label="Page number" min="1" max={last} value={result.page} />
      </form>
      <span class="list-of">of&nbsp; {fmt(last)}</span>
      {#if result.page < last}
        <a aria-label="Next page" rel="next" href={listHref(page.url, { page: result.page + 1 })}>›</a>
        <a href={listHref(page.url, { page: last })}>Last</a>
      {:else}<span class="disabled" aria-label="Next page">›</span><span class="disabled">Last</span>{/if}
    </nav>
  </div>
</section>
