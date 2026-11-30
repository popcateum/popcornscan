<script lang="ts">
  import type { Snippet } from 'svelte';
  let {
    title,
    crumb = title,
    tabs,
    description,
    symbol,
    spacious = false,
  }: {
    title: string;
    crumb?: string;
    tabs?: Snippet;
    description?: Snippet;
    symbol?: 'validators' | 'trophy';
    spacious?: boolean;
  } = $props();
</script>

<header class="list-header" class:with-tabs={Boolean(tabs)} class:spacious>
  <div class="container">
    <div class="list-heading">
      <div class="list-heading-line">
        <h1>
          {#if symbol === 'validators'}
            <svg
              aria-hidden="true"
              width="23"
              height="21"
              viewBox="0 0 24 22"
              fill="none"
              stroke="currentColor"
              stroke-width="1.5"
            >
              <circle cx="9" cy="7" r="3.5" /><path d="M2 19v-2.3a7 5 0 0 1 14 0V19z" /><path
                d="M16 4a3 3 0 0 1 0 6m2.2 2c2 .5 3.5 2 3.5 4.2v1.3h-3"
              />
            </svg>
          {:else if symbol === 'trophy'}<span class="list-trophy" aria-hidden="true">🏆</span>{/if}{title}
        </h1>
        <nav class="list-crumb" aria-label="Breadcrumb">
          <a href="/">Home</a><span aria-hidden="true">/</span><span aria-current="page">{crumb}</span>
        </nav>
      </div>
      {#if tabs}<nav class="list-tabs" aria-label="Validator status">{@render tabs()}</nav>{/if}
    </div>
  </div>
</header>
{#if description}<div class="container">
    <div class="list-description" class:spacious>
      <span aria-hidden="true" class="list-info">i</span>
      <p>{@render description()}</p>
    </div>
  </div>{/if}
