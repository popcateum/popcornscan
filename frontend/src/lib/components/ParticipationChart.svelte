<script lang="ts">
  import type { Participation } from '$lib/types';
  import { pct, utc } from '$lib/display';

  export let points: Participation[] = [];
  export let expanded = false;

  const timeLabel = new Intl.DateTimeFormat('en-US', { hour: '2-digit', minute: '2-digit', hour12: true, timeZone: 'UTC' });
  let selected: number | null = null;

  function plot(samples: Participation[]) {
    const ordered = samples.filter(p => Number.isFinite(p.rate) && Number.isFinite(Date.parse(p.timestamp)))
      .sort((a, b) => Date.parse(a.timestamp) - Date.parse(b.timestamp));
    if (!ordered.length) return null;

    const rates = ordered.map(p => p.rate);
    const low = Math.min(...rates);
    const high = Math.max(...rates);
    const spread = Math.max(high - low, 0.06);
    const scale = 10 ** Math.floor(Math.log10(spread / 2));
    const step = ([1, 2, 5, 10].find(i => i * scale >= spread / 2) ?? 10) * scale;
    const top = Math.min(100, Math.ceil((high + 0.00001) / step) * step);
    const bottom = Math.max(0, Math.min(top - step * 2, Math.floor(low / step) * step));
    const first = Date.parse(ordered[0].timestamp);
    const last = Date.parse(ordered[ordered.length - 1].timestamp);
    const coords = ordered.map(sample => ({
      ...sample,
      x: last === first ? 50 : 100 * (Date.parse(sample.timestamp) - first) / (last - first),
      y: 100 * (top - sample.rate) / (top - bottom)
    }));
    const axis = [top, (top + bottom) / 2, bottom].map(n => Number(n.toFixed(3)) + '%');
    let path = 'M' + coords[0].x + ' ' + coords[0].y;
    for (let i = 1; i < coords.length; i++) {
      const previous = coords[i - 1];
      const point = coords[i];
      const mid = (previous.x + point.x) / 2;
      path += ' C' + mid + ' ' + previous.y + ' ' + mid + ' ' + point.y + ' ' + point.x + ' ' + point.y;
    }
    return { coords, path, axis, start: first, end: last };
  }
  $: chart = plot(points);
  $: active = selected == null ? null : chart?.coords[selected];
  $: spokenPoint = active ?? chart?.coords.at(-1);

  function inspect(event: PointerEvent) {
    if (!chart) return;
    const bounds = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const x = 100 * (event.clientX - bounds.left) / bounds.width;
    let nearest = 0;
    for (let i = 1; i < chart.coords.length; i++) {
      if (Math.abs(chart.coords[i].x - x) < Math.abs(chart.coords[nearest].x - x)) nearest = i;
    }
    selected = nearest;
  }

  function keydown(event: KeyboardEvent) {
    if (!chart) return;
    const last = chart.coords.length - 1;
    if (event.key === 'ArrowLeft') selected = Math.max(0, (selected ?? last) - 1);
    else if (event.key === 'ArrowRight') selected = Math.min(last, (selected ?? 0) + 1);
    else if (event.key === 'Home') selected = 0;
    else if (event.key === 'End') selected = last;
    else if (event.key === 'Escape') selected = null;
    else return;
    event.preventDefault();
  }
</script>

{#if chart}
  <div class="chart" class:expanded>
    <div class="vertical" aria-hidden="true">
      {#each chart.axis as label}<span>{label}</span>{/each}
    </div>
    <div class="plot" role="slider" tabindex="0" aria-label="Explore network participation by epoch"
      aria-valuemin={1} aria-valuemax={chart.coords.length} aria-valuenow={(selected ?? (chart.coords.length - 1)) + 1}
      aria-valuetext={spokenPoint ? 'Epoch ' + spokenPoint.epoch + ', ' + pct(spokenPoint.rate) : ''}
      onpointermove={inspect} onpointerleave={() => selected = null} onkeydown={keydown}
      onfocus={() => selected = chart ? chart.coords.length - 1 : null} onblur={() => selected = null}>
      <svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">
        <path d={chart.path} fill="none" class="series" vector-effect="non-scaling-stroke" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
      {#if active}
        <span class="marker" style:left={active.x + '%'} style:top={active.y + '%'}></span>
        <div class="tooltip" class:align-end={active.x >= 50} style:left={active.x + '%'} aria-hidden="true">
          {utc(active.timestamp)} UTC<br/>Epoch {active.epoch} · <strong>{pct(active.rate)}</strong>
        </div>
      {:else if chart.coords.length === 1}
        <span class="marker" style:left="50%" style:top={chart.coords[0].y + '%'}></span>
      {/if}
    </div>
    <div class="times" aria-hidden="true">
      <span>{timeLabel.format(chart.start)}</span>
      {#if chart.start !== chart.end}<span>{timeLabel.format((chart.start + chart.end) / 2)}</span><span>{timeLabel.format(chart.end)}</span>{/if}
    </div>
  </div>
{:else}
  <p class="chart-empty">No participation data available.</p>
{/if}

<style>
  .chart { display: grid; grid-template-columns: max-content 1fr; grid-template-rows: minmax(0, 1fr) auto; gap: 3px 9px; height: 106px; padding: 17px 18px 0 0; color: var(--subtle); font-size: .6875rem; line-height: 1; }
  .expanded { height: 260px; font-size: .8rem; padding: 1rem 0; }
  .vertical { grid-column: 1; grid-row: 1; display: flex; flex-direction: column; justify-content: space-between; align-items: end; }
  .plot { grid-column: 2; grid-row: 1; min-width: 0; min-height: 0; position: relative; margin-block: .32rem; }
  svg { position: absolute; inset: 0; width: 100%; height: 100%; display: block; overflow: visible; }
  
  .series { stroke: var(--ink); stroke-width: 1; }
  .marker { position: absolute; width: 6px; height: 6px; background: var(--ink); border-radius: 50%; transform: translate(-50%,-50%); pointer-events: none; }
  .tooltip { position: absolute; bottom: 62%; z-index: 1; font-size: .72rem; white-space: nowrap; line-height: 1.5; padding: 5px 8px; border: 1px solid var(--line); border-radius: 4px; color: var(--ink); background: var(--surface); box-shadow: var(--shadow); pointer-events: none; }
  .tooltip.align-end { transform: translateX(-100%); }
  .times { grid-column: 2; display: flex; justify-content: space-between; gap: 2px; }
  .chart-empty { color: var(--muted); font-size: .94rem; padding: 1rem 0; }
</style>
