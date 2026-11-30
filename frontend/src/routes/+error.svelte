<script lang="ts">
  import { page } from '$app/state';
  import { DEFAULT_BRAND_NAME } from '$lib/types';
  const title = $derived(
    page.status === 404
      ? 'Record not found'
      : page.status === 400
        ? 'Invalid request'
        : 'Explorer unavailable',
  );
</script>

<svelte:head><title>{page.status} | {page.data.brandName || DEFAULT_BRAND_NAME}</title></svelte:head>

<main class="container error-page">
  <section>
    <h1>{title}</h1>
    <p>{page.error?.message}</p>
    <a href="/">Back Home</a>
  </section>
  <img src="/search-explorer.svg" width="520" height="470" alt="" />
</main>

<style>
  .error-page {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 30px;
    align-items: center;
    padding-block: 4rem;
  }
  h1 {
    font-size: 1.75rem;
    margin: 0 0 0.4rem;
    font-weight: 500;
  }
  p {
    margin: 0 0 1rem;
    color: var(--muted);
  }
  a {
    display: inline-block;
    background: var(--link);
    color: var(--surface);
    padding: 0.65rem 1rem;
    border-radius: 0.3rem;
  }
  img {
    width: 100%;
    max-width: 540px;
    height: auto;
    justify-self: center;
  }
  @media (max-width: 767px) {
    .error-page {
      grid-template-columns: 1fr;
      padding-block: 2rem;
    }
    img {
      grid-row: 1;
      width: 80%;
    }
  }
</style>
