<script lang="ts">
  import { fmt } from '$lib/display';
  let { history }: { history: { date: string; count: number }[] } = $props();
  const maximum = $derived(Math.max(0, ...history.map((day) => day.count)));
  const tickDate = (date: string) =>
    new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', timeZone: 'UTC' }).format(
      new Date(date + 'T00:00:00Z'),
    );
</script>

<figure class="history" aria-label="Daily deposit counts in indexed canonical blocks">
  {#if history.length}
    <div class="axis"><span>{fmt(maximum || 1)}</span><span>0</span></div>
    <div class="plot">
      {#each history as day}
        <div class="day" title={day.date + ' UTC · ' + fmt(day.count) + ' deposits'}>
          <span class="bar" style:height={(maximum ? (100 * day.count) / maximum : 0) + '%'}></span>
          <span class="sr-only">{day.date}, {fmt(day.count)} deposits</span>
        </div>
      {/each}
      {#if maximum === 0}<p>No deposits in this indexed period.</p>{/if}
    </div>
    <figcaption>
      <span>{tickDate(history[0].date)}</span>{#if history.length > 1}<span>
          {tickDate(history[history.length - 1].date)}
        </span>{/if}
    </figcaption>
  {:else}
    <p class="waiting">Daily deposit counts will appear when slots are indexed.</p>
  {/if}
</figure>

<style>
  .history {
    display: grid;
    grid-template-columns: 2rem minmax(0, 1fr);
    grid-template-rows: 1fr auto;
    gap: 0.25rem 0.4rem;
    padding: 8px 0.25rem 0 0;
    height: 110px;
    margin: 0 0 24px;
    font-size: 0.75rem;
    color: var(--muted);
  }
  .axis,
  .history figcaption {
    display: flex;
    justify-content: space-between;
  }
  .axis {
    flex-direction: column;
    text-align: right;
  }
  .plot {
    display: flex;
    position: relative;
    align-items: stretch;
    gap: 1px;
    border-top: 1px solid var(--line);
    border-bottom: 1px solid var(--subtle);
    background: repeating-linear-gradient(to right, transparent 0 calc(10% - 1px), var(--line) 10%);
  }
  .day {
    display: flex;
    align-items: flex-end;
    justify-content: center;
    flex: 1;
    min-width: 0;
  }
  .bar {
    width: 70%;
    max-width: 44px;
    display: block;
    background: color-mix(in srgb, var(--muted) 37%, var(--surface));
  }
  .day:hover .bar {
    background: var(--link);
  }
  .plot p,
  .waiting {
    margin: auto;
    text-align: center;
  }
  .plot p {
    position: absolute;
    inset: 0;
    align-content: center;
    pointer-events: none;
  }
  .waiting {
    grid-column: 1/-1;
  }
  .history figcaption {
    grid-column: 2;
  }
</style>
