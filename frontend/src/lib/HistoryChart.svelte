<script lang="ts">
  import { onMount } from 'svelte';
  import type { ChartSample } from '$lib/types';
  import type { createPlot } from '$lib/statistic-plot';
  let {
    history,
    metric,
    title,
    unit,
    network,
    brandName,
  }: { history: ChartSample[]; metric: 'rate' | 'voted'; title: string; unit: string; network: string; brandName: string } =
    $props();
  const samples = $derived(
    history.flatMap((p) =>
      p[metric] == null ? [] : [[Date.parse(p.timestamp), p[metric]] as [number, number]],
    ),
  );
  const first = $derived(samples[0]?.[0] ?? 0),
    last = $derived(samples.at(-1)?.[0] ?? 0);
  const day = 86400000;
  const presets = $derived(
    last - first < 2 * day
      ? ([
          ['1h', 1 / 24],
          ['6h', 0.25],
          ['1d', 1],
          ['All', 0],
        ] as const)
      : ([
          ['1m', 30],
          ['3m', 90],
          ['6m', 180],
          ['1y', 365],
          ['All', 0],
        ] as const),
  );
  let chart: ReturnType<typeof createPlot> | undefined;
  let element = $state<HTMLDivElement>();
  let selected = $state('All'),
    start = $state(''),
    end = $state('');
  const isoDay = (t: number) => new Date(t).toISOString().slice(0, 10);
  function range(a: number, b: number, label: string) {
    const l = Math.max(first, a),
      h = Math.min(last, b);
    if (!Number.isFinite(l) || !Number.isFinite(h) || l > h) return;
    start = isoDay(l);
    end = isoDay(h);
    selected = label;
    chart?.select(l, h);
  }
  function download(format: 'svg' | 'csv') {
    if (!chart) return;
    const a = document.createElement('a');
    a.download = (metric === 'rate' ? 'participation' : 'voted-stake') + '.' + format;
    a.href =
      format === 'svg'
        ? chart.svg()
        : URL.createObjectURL(
            new Blob(
              [
                'timestamp_utc,' +
                  metric +
                  '\n' +
                  samples.map(([x, y]) => new Date(x).toISOString() + ',' + y).join('\n'),
              ],
              { type: 'text/csv;charset=utf-8' },
            ),
          );
    a.click();
    if (format === 'csv') setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  onMount(() => {
    if (!samples.length) return;
    let closed = false;
    start = isoDay(first);
    end = isoDay(last);
    void import('$lib/statistic-plot').then(({ createPlot }) => {
      if (closed || !element) return;
      chart = createPlot(element, samples, unit, title, metric === 'voted', (a, b) => {
        start = isoDay(a);
        end = isoDay(b);
        selected = '';
      });
      if (last - first > 7 * day) range(last - 7 * day, last, '');
    });
    return () => {
      closed = true;
      chart?.dispose();
    };
  });
</script>

<section class="panel stock" class:populated={samples.length > 0} aria-label={title}>
  <h2>{title}</h2>
  <p class="source">Source: {brandName} · {network}</p>
  {#if samples.length}
    <details class="export">
      <summary aria-label="Chart options" title="Chart options">
        <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">
          <path
            d="M2 4h14M2 9h14M2 14h14"
            fill="none"
            stroke="currentColor"
            stroke-width="2.5"
            stroke-linecap="round"
          />
        </svg>
      </summary>
      <div>
        <button onclick={() => window.print()}>Print chart</button><button onclick={() => download('svg')}>
          Download SVG
        </button><button onclick={() => download('csv')}>Download CSV</button>
      </div>
    </details>
    <p class="guide">
      <span class="mouse-guide">Click and drag in the plot area to zoom in</span><span class="touch-guide">
        Use the navigator to zoom in
      </span>
    </p>
    <div class="tools">
      <div class="ranges" aria-label="Chart range">
        <span>Zoom</span>
        {#each presets as [label, days]}<button
            aria-pressed={selected === label}
            onclick={() => range(days ? last - day * days : first, last, label)}
          >
            {label}
          </button>{/each}
      </div>
      <div class="dates">
        <label>
          From <input
            type="date"
            aria-label="Chart start date"
            min={isoDay(first)}
            max={end || isoDay(last)}
            value={start}
            onchange={(e) => range(Date.parse(e.currentTarget.value), Date.parse(end) + day - 1, '')}
          />
        </label>
        <label>
          To <input
            type="date"
            aria-label="Chart end date"
            min={start || isoDay(first)}
            max={isoDay(last)}
            value={end}
            onchange={(e) => range(Date.parse(start), Date.parse(e.currentTarget.value) + day - 1, '')}
          />
        </label>
      </div>
    </div>
    <div bind:this={element} class="plot" role="img" aria-label={title + ' over indexed chain time'}></div>
  {:else}
    <p class="empty">No measurements are available for this network yet.</p>
  {/if}
</section>

<style>
  .stock {
    position: relative;
    padding: 1.2rem 0.9rem 0.5rem;
    text-align: center;
  }
  h2 {
    font:
      400 1.06rem/1.4 Roboto,
      Arial,
      sans-serif;
    margin-bottom: 2px;
  }
  .source,
  .guide {
    color: var(--muted);
    font-size: 0.8rem;
    line-height: 1.4;
  }
  .tools,
  .ranges,
  .dates,
  .dates label {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .tools {
    margin: 0.65rem 0.75rem 0 3.7rem;
    flex-wrap: wrap;
    justify-content: space-between;
    row-gap: 10px;
  }
  .ranges,
  .dates {
    font:
      400 0.77rem/1.3 Roboto,
      Arial,
      sans-serif;
    color: var(--muted);
  }
  .ranges button {
    border: 0;
    background: var(--soft);
    color: var(--ink);
    border-radius: 2px;
    padding: 4px 9px;
    font-size: 0.78rem;
  }
  .ranges button[aria-pressed='true'] {
    background: var(--line-input);
    font-weight: 600;
  }
  .dates {
    gap: 0.8rem;
  }
  .dates input {
    color: var(--ink);
    background: var(--surface);
    border: 1px solid var(--line-input);
    border-radius: 2px;
    padding: 2px;
    font-size: 0.77rem;
  }
  .stock.populated {
    height: 676px;
    display: flex;
    flex-direction: column;
  }
  .plot {
    min-height: 0;
    flex: 1;
    width: 100%;
  }
  .touch-guide {
    display: none;
  }
  .export {
    position: absolute;
    right: 1.25rem;
    top: 1.25rem;
    z-index: 2;
  }
  .export summary {
    list-style: none;
    display: grid;
    place-items: center;
    width: 28px;
    height: 28px;
    color: var(--muted);
    cursor: pointer;
  }
  .export summary::-webkit-details-marker {
    display: none;
  }
  .export div {
    position: absolute;
    right: 0;
    top: 100%;
    min-width: 10rem;
    padding: 4px;
    background: var(--surface);
    border: 1px solid var(--line);
    box-shadow: var(--shadow);
  }
  .export button {
    display: block;
    width: 100%;
    background: var(--surface);
    border: none;
    text-align: left;
    color: var(--ink);
    font-size: 0.84rem;
    padding: 0.4rem 0.7rem;
  }
  .export button:hover {
    background: var(--soft);
  }
  @media (pointer: coarse) {
    .touch-guide {
      display: inline;
    }
    .mouse-guide {
      display: none;
    }
  }
  @media print {
    .export,
    .tools {
      display: none;
    }
  }
  .empty {
    padding: 8rem 1rem;
    color: var(--muted);
  }
  @media (max-width: 600px) {
    .stock {
      padding: 1rem 0.3rem 0.25rem;
    }
    .export {
      right: 0.5rem;
      top: 1rem;
    }
    .tools {
      margin: 0.8rem 0.5rem 0;
    }
    .dates {
      gap: 0.35rem;
      flex-wrap: wrap;
    }
    .dates input {
      max-width: 8.2rem;
    }
  }
</style>
