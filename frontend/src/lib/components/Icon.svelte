<script lang="ts">
  export let name: 'search' | 'home' | 'down' | 'menu' | 'close' | 'eth' | 'user' | 'moon' | 'sun' | 'trophy' | 'external' | 'clock' | 'blocks' | 'calendar' | 'fork' | 'skip' | 'slashed' | 'deposit' | 'chart' | 'directory' | 'book' | 'coins';
  export let size = 16;
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  {#if name === 'search'}
    <circle cx="10.5" cy="10.5" r="6.5"/><path d="m16 16 5 5"/>
  {:else if name === 'home'}
    <path d="m2 11 10-8 10 8-2 1.8-1.2-.9V21h-5v-6H10v6H5.2v-9.1l-1.2.9z" stroke="none" fill="currentColor"/>
  {:else if name === 'down'}
    <path d="m6 9 6 6 6-6"/>
  {:else if name === 'menu'}
    <path d="M3 7h18M3 12h18M3 17h18"/>
  {:else if name === 'close'}
    <path d="m6 6 12 12m0-12L6 18"/>
  {:else if name === 'eth'}
    <path d="M12 1 5.3 12 12 16l6.7-4L12 1Z" fill="currentColor" stroke="none"/><path d="m12 17.5-6.7-4L12 23l6.7-9.5-6.7 4Z" fill="currentColor" stroke="none"/><path d="M12 1v15l6.7-4L12 1Zm0 16.5V23l6.7-9.5-6.7 4Z" fill="black" opacity=".23" stroke="none"/>
  {:else if name === 'user'}
    <circle cx="12" cy="7.8" r="3.1"/><path d="M5.5 20v-1.3c0-3 2.8-5 6.5-5s6.5 2 6.5 5V20Z"/>
  {:else if name === 'trophy'}
    <path d="M8 3h8v5.5c0 4-1.9 6-4 6s-4-2-4-6ZM8 6H4v1c0 3.2 1.8 5.2 5.1 5.4M16 6h4v1c0 3.2-1.8 5.2-5.1 5.4M12 14.8v4M8 21h8M10 19h4"/>
  {:else if name === 'moon'}
    <path d="M21 13.1a9 9 0 0 1-10.1-10 9 9 0 1 0 10.1 10Z"/>
  {:else if name === 'sun'}
    <circle cx="12" cy="12" r="4"/><path d="M12 2v2m0 16v2M2 12h2m16 0h2M4.9 4.9l1.4 1.4m11.4 11.4 1.4 1.4m0-14.2-1.4 1.4M6.3 17.7l-1.4 1.4"/>
  {:else if name === 'clock'}
    <circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>
  {:else if name === 'blocks'}
    <path d="M3 3h7v7H3zm11 0h7v7h-7zM3 14h7v7H3zm11 0h7v7h-7z"/>
  {:else if name === 'calendar'}
    <rect x="3" y="5" width="18" height="16" rx="2"/><path d="M7 3v4m10-4v4M3 10h18"/>
  {:else if name === 'fork'}
    <circle cx="6" cy="5" r="2.5"/><circle cx="6" cy="19" r="2.5"/><circle cx="18" cy="5" r="2.5"/><path d="M6 7.5v9m0-1c4-6 12 0 12-8"/>
  {:else if name === 'skip'}
    <rect x="3" y="4" width="18" height="16" rx="2"/><path d="m10 8 4 4-4 4"/>
  {:else if name === 'slashed'}
    <circle cx="10" cy="7" r="3.2"/><path d="M3.5 20v-1.5c0-3 2.4-5 6.5-5M3 21l18-18"/>
  {:else if name === 'deposit'}
    <path d="M12 2v12m-4-4 4 4 4-4M5 9l-3 8v4h20v-4l-3-8M2 17h5l2 2h6l2-2h5"/>
  {:else if name === 'chart'}
    <path d="M3 3v18h18M7 15l4-5 4 2 5-7"/>
  {:else if name === 'directory'}
    <rect x="4" y="3" width="16" height="18" rx="2"/><path d="M7 3v18m4-13h5m-5 4h5"/>
  {:else if name === 'book'}
    <path d="M3 3h6c2 0 3 1 3 3 0-2 1-3 3-3h6v15h-6c-2 0-3 1-3 3 0-2-1-3-3-3H3z"/>
  {:else if name === 'coins'}
    <ellipse cx="10" cy="6" rx="7" ry="3"/><path d="M3 6v5c0 4 14 4 14 0V6M3 11v5c0 3 10 4 14 1m4-7v7c0 3-5 5-8 5"/>
  {:else if name === 'external'}
    <path d="M14 3h7v7m0-7L10 14m0-9H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5"/>
  {/if}
</svg>
