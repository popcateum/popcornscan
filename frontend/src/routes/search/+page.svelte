<script lang="ts">
  import type { PageData } from './$types';
  import ListHeading from '$lib/lists/ListHeading.svelte';
  import '$lib/lists/list.css';
  let { data }: { data: PageData } = $props();
  const groups = { block: 'blocks', epoch: 'epochs', validator: 'validators' };
  const types = { block: 'Slot', epoch: 'Epoch', validator: 'Validator' };
  const missing = $derived(Boolean(data.q && !data.results.length));
</script>

{#snippet searchForm()}
  <form class="search-form" action="/search" method="get" role="search">
    <input
      type="search"
      name="q"
      aria-label="Search the indexed chain"
      value={data.q}
      maxlength="100"
      placeholder="Epoch / Slot / Public Key"
    />
    <button type="submit">Search</button>
  </form>
{/snippet}
<svelte:head><title>{missing ? 'Search not found' : 'Search'} | {data.brandName}</title></svelte:head>
{#if missing}
  <main class="container search-empty">
    <div class="search-empty-copy">
      <h1>Search not found</h1>
      <p>No indexed records match <strong>{data.q}</strong>.</p>
      <p>Search for an epoch, slot, block root, validator index or public key.</p>
      {@render searchForm()}
      <a class="search-home" href="/">Back Home</a>
    </div>
    <img src="/search-explorer.svg" alt="" class="search-art" width="520" height="470" />
  </main>
{:else}
  <main class="list-page">
    <ListHeading title="Beacon Chain Search" crumb="Search" />
    <div class="container search-valid">
      {@render searchForm()}
      {#if data.q}<section class="list-card">
          <div class="list-toolbar">
            <p class="list-count">
              {data.results.length}
              {data.results.length === 1 ? 'match' : 'matches'} for <strong>{data.q}</strong>
            </p>
          </div>
          <table class="list-grid">
            <thead><tr><th>Type</th><th>Result</th></tr></thead><tbody>
              {#each data.results as match}<tr>
                  <td>{types[match.type]}</td><td>
                    <a href={'/' + groups[match.type] + '/' + (match.root ?? match.id)}>{match.label}</a>
                  </td>
                </tr>{/each}
            </tbody>
          </table>
        </section>{:else}<p class="list-dim">
          Enter an epoch, slot, block root, validator index or public key.
        </p>{/if}
    </div>
  </main>
{/if}

<style>
  .search-empty {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 30px;
    align-items: start;
    padding-top: 4rem;
    padding-bottom: 4rem;
  }
  .search-empty-copy {
    padding-top: 5rem;
  }
  .search-empty h1 {
    font-size: 2rem;
    font-weight: 500;
    line-height: 1.4;
    margin: 0 0 0.5rem;
  }
  .search-empty p {
    margin: 0 0 0.4rem;
    overflow-wrap: anywhere;
  }
  .search-art {
    display: block;
    width: 100%;
    height: auto;
  }
  .search-form {
    display: flex;
    max-width: 29rem;
    margin: 1rem 0;
  }
  .search-form input {
    min-width: 0;
    flex: 1;
    color: var(--ink);
    background: var(--surface);
    border: 1px solid var(--line-input);
    border-radius: 0.3rem 0 0 0.3rem;
    padding: 0.5rem 0.75rem;
  }
  .search-form button,
  .search-home {
    color: var(--surface);
    background: var(--link);
    border: 1px solid var(--link);
    padding: 0.5rem 0.85rem;
    border-radius: 0 0.3rem 0.3rem 0;
  }
  .search-home {
    border-radius: 0.3rem;
    display: inline-flex;
    font-size: 0.9rem;
  }
  .search-valid {
    margin-top: 1.5rem;
  }
  .search-valid .list-card {
    padding-bottom: 0;
  }
  @media (max-width: 767px) {
    .search-empty {
      grid-template-columns: 1fr;
      gap: 1.5rem;
      padding-top: 4rem;
    }
    .search-art {
      grid-row: 1;
      width: 80%;
      aspect-ratio: 1 / 1.07;
      object-fit: contain;
      margin: auto;
    }
    .search-empty-copy {
      padding-top: 0;
    }
    .search-empty h1 {
      font-size: 1.55rem;
    }
  }
</style>
