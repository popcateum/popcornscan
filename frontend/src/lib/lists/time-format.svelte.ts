import { onMount } from 'svelte';

export function useTimeFormat() {
  let utc = $state(false);
  const key = 'popcornscan-time-format';
  onMount(() => {
    try {
      utc = localStorage.getItem(key) === 'utc';
    } catch {
      /* Storage can be disabled. */
    }
  });
  return {
    get utc() {
      return utc;
    },
    toggle() {
      utc = !utc;
      try {
        localStorage.setItem(key, utc ? 'utc' : 'age');
      } catch {
        /* Keep the in-page value. */
      }
    },
  };
}
