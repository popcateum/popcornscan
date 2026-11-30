<script lang="ts">
  let {
    title,
    description,
    directory = false,
  }: { title: string; description: string; directory?: boolean } = $props();
</script>

<div class="head">
  <h1>{title}</h1>
  <nav aria-label="Breadcrumb">
    <a href="/">Home</a>
    {#if !directory}<span>/</span><a href="/statistics">Statistics</a>{/if}
    <span>/</span><span aria-current="page">{title}</span>
  </nav>
</div>
<p class="info">
  <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
    <circle cx="8" cy="8" r="6.9" fill="none" stroke="currentColor" /><path
      d="M8 7v4m0-6v.6"
      stroke="currentColor"
      stroke-width="1.3"
    />
  </svg>{description}
</p>

<style>
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    border-bottom: 1px solid var(--line);
    padding: 1rem 0 0.5rem;
  }
  h1 {
    margin: 0 0 0.5rem;
    font-size: 1.15rem;
    font-weight: 500;
    line-height: 1.4;
  }
  nav {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 0.5rem;
    font-size: 0.8125rem;
    color: var(--muted);
    margin-bottom: 0.5rem;
  }
  .info {
    display: flex;
    align-items: baseline;
    gap: 0.35rem;
    margin: 1rem 0;
    font-size: 0.875rem;
    color: var(--muted);
    line-height: 1.55;
  }
  .info svg {
    align-self: flex-start;
    margin-top: 3px;
    flex-shrink: 0;
  }
  @media (max-width: 767px) {
    .head {
      display: block;
    }
  }
</style>
