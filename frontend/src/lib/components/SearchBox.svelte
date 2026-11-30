<script lang="ts">
  import { goto, afterNavigate } from '$app/navigation';
  import { onDestroy } from 'svelte';
  import type { SearchMatch } from '$lib/types';
  import Icon from './Icon.svelte';

  export let compact = false;
  let matches: SearchMatch[] = [];
  let active = -1;
  let timer: ReturnType<typeof setTimeout>;
  let controller: AbortController | undefined;
  let input: HTMLInputElement;
  $: listId = compact ? 'utility-suggestions' : 'hero-suggestions';

  const groups = { block: 'blocks', epoch: 'epochs', validator: 'validators' };
  const href = (match: SearchMatch) => '/' + groups[match.type] + '/' + (match.root ?? match.id);

  function close() {
    clearTimeout(timer);
    controller?.abort();
    controller = undefined;
    active = -1;
    matches = [];
  }

  function suggest() {
    close();
    const q = input.value.trim();
    if (!q || q.length > 100) return;
    const request = new AbortController();
    controller = request;
    timer = setTimeout(async () => {
      try {
        const response = await fetch('/search/suggestions?' + new URLSearchParams({ q }), { signal: request.signal });
        if (!response.ok) return;
        const data: { results: SearchMatch[] } = await response.json();
        if (!request.signal.aborted) matches = data.results;
      } catch {
        // The regular search form remains available when suggestions cannot be fetched.
      }
    }, 180);
  }

  function keydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      const wasOpen = matches.length > 0;
      close();
      if (wasOpen) { event.preventDefault(); event.stopPropagation(); }
      return;
    }
    if (!matches.length) return;
    if (event.key === 'ArrowDown') active = (active + 1) % matches.length;
    else if (event.key === 'ArrowUp') active = active < 0 ? matches.length - 1 : (active - 1 + matches.length) % matches.length;
    else if (event.key === 'Enter' && active >= 0) {
      const url = href(matches[active]);
      close();
      void goto(url);
    } else return;
    event.preventDefault();
  }

  afterNavigate(close);
  onDestroy(close);
</script>

<form action="/search" method="GET" role="search" class="scan-search" class:compact aria-label={compact ? 'Search the explorer' : 'Search the beacon chain'}>
  <input bind:this={input} name="q" type="search" required maxlength="100" placeholder="Search by Epoch / Slot / PublicKey"
    role="combobox" aria-autocomplete="list" aria-expanded={matches.length > 0} aria-controls={listId}
    aria-activedescendant={active >= 0 ? listId + '-' + active : undefined}
    aria-label="Epoch, slot, block root, validator index or public key" autocomplete="off" spellcheck="false"
    oninput={suggest} onfocus={suggest} onblur={close} onkeydown={keydown} />
  <button type="submit" aria-label="Search"><Icon name="search" size={compact ? 15 : 18} /></button>
  {#if matches.length}
    <div id={listId} role="listbox" aria-label="Matching records" class="suggestions">
      {#each matches as match, index}
        <a href={href(match)} role="option" tabindex="-1" aria-selected={active === index} id={listId + '-' + index}
          onpointerdown={(event) => event.preventDefault()}>
          <Icon name={match.type === 'validator' ? 'user' : match.type === 'epoch' ? 'clock' : 'blocks'} size={14} />{match.label}
        </a>
      {/each}
    </div>
  {/if}
</form>

<style>
  .scan-search { position: relative; display: flex; width: 100%; height: 43.6px; }
  input { flex: 1 1 auto; min-width: 0; outline: 0; border: 1px solid var(--line-input); border-right: 0; border-radius: 5px 0 0 5px; background: var(--surface); color: var(--ink); padding: 0 .85rem; }
  input::placeholder { color: var(--muted); opacity: 1; }
  input:focus { border-color: var(--link); box-shadow: 0 0 0 3px rgb(51 122 254 / .12); }
  button { display: grid; place-items: center; width: 42px; flex-shrink: 0; border: 0; border-radius: 0 5px 5px 0; background: #337afe; color: white; }
  button:hover { background: #2168e7; }
  .suggestions { position: absolute; z-index: 10; inset: calc(100% + 2px) 0 auto; padding: 4px; background: var(--surface); border: 1px solid var(--line); box-shadow: var(--shadow); border-radius: 4px; }
  .suggestions a { display: flex; align-items: center; gap: 8px; color: var(--ink); padding: 6px 9px; border-radius: 3px; font-size: .875rem; }
  .suggestions a[aria-selected="true"], .suggestions a:hover { color: var(--link); background: var(--soft); text-decoration: none; }
  .compact { height: 32.6px; }
  .compact input, .compact button { background: #1c3d67; border: 0; color: white; }
  .compact:focus-within { outline: 1px solid #86b0e5; border-radius: 5px; }
  .compact input { padding-left: .75rem; font-size: .875rem; box-shadow: none; }
  .compact input::placeholder { color: #a8bfdb; }
  .compact button { width: 35px; }
</style>
