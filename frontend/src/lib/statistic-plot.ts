import { use, init } from 'echarts/core';
import { LineChart } from 'echarts/charts';
import { GridComponent, TooltipComponent, DataZoomComponent } from 'echarts/components';
import { SVGRenderer } from 'echarts/renderers';
import { fmt } from '$lib/display';

use([LineChart, GridComponent, TooltipComponent, DataZoomComponent, SVGRenderer]);

export function createPlot(
  element: HTMLElement,
  samples: [number, number][],
  unit: string,
  name: string,
  area: boolean,
  updateRange: (a: number, b: number) => void,
) {
  const chart = init(element, undefined, { renderer: 'svg' });
  const first = samples[0][0],
    last = samples[samples.length - 1][0];
  const span = last - first;
  const isSingle = span === 0;
  let low = first,
    high = last;
  function select(start: number, end: number) {
    low = start;
    high = end;
    chart.dispatchAction({ type: 'dataZoom', startValue: start, endValue: end });
  }
  let dragStart: number | null = null;
  const box = document.createElement('div');
  Object.assign(box.style, {
    position: 'absolute',
    top: '14px',
    bottom: '96px',
    background: 'rgba(105,132,170,.22)',
    pointerEvents: 'none',
    display: 'none',
  });
  element.style.position = 'relative';
  element.append(box);
  const pixelX = (event: PointerEvent) =>
    Math.max(0, Math.min(element.clientWidth, event.clientX - element.getBoundingClientRect().left));
  function press(e: PointerEvent) {
    const x = pixelX(e),
      y = e.clientY - element.getBoundingClientRect().top;
    if (
      isSingle ||
      e.button !== 0 ||
      e.pointerType !== 'mouse' ||
      !chart.containPixel({ gridIndex: 0 }, [x, y])
    )
      return;
    dragStart = x;
    element.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (dragStart === null) return;
    const x = pixelX(e);
    Object.assign(box.style, {
      display: 'block',
      left: Math.min(x, dragStart) + 'px',
      width: Math.abs(x - dragStart) + 'px',
    });
  }
  function release(e: PointerEvent) {
    if (dragStart === null) return;
    const start = dragStart,
      x = pixelX(e);
    dragStart = null;
    box.style.display = 'none';
    if (element.hasPointerCapture(e.pointerId)) element.releasePointerCapture(e.pointerId);
    if (e.type === 'pointercancel' || Math.abs(start - x) < 8) return;
    const a = Math.max(first, chart.convertFromPixel({ xAxisIndex: 0 }, Math.min(x, start)) as number);
    const b = Math.min(last, chart.convertFromPixel({ xAxisIndex: 0 }, Math.max(x, start)) as number);
    select(a, b);
    updateRange(a, b);
  }
  element.addEventListener('pointerdown', press);
  element.addEventListener('pointermove', move);
  element.addEventListener('pointerup', release);
  element.addEventListener('pointercancel', release);
  const date = new Intl.DateTimeFormat('en-GB', {
    day: '2-digit',
    month: 'short',
    hour: '2-digit',
    minute: '2-digit',
    timeZone: 'UTC',
  });
  function draw() {
    const css = getComputedStyle(element);
    const ink = css.getPropertyValue('--muted').trim();
    const grid = css.getPropertyValue('--line').trim();
    const panel = css.getPropertyValue('--surface').trim();
    const dark = document.documentElement.dataset.theme === 'dark';
    chart.setOption({
      useUTC: true,
      animation: false,
      textStyle: { fontFamily: 'Roboto, Arial, sans-serif', color: ink },
      grid: { top: 14, left: element.clientWidth < 520 ? 55 : 60, right: 20, bottom: 96 },
      tooltip: {
        trigger: 'axis',
        confine: true,
        backgroundColor: panel,
        borderColor: grid,
        textStyle: { color: ink, fontSize: 12 },
        valueFormatter: (value: number) => fmt(value) + (area ? ' ' : '') + unit,
        axisPointer: { type: 'line', lineStyle: { color: ink, type: 'dotted' } },
      },
      xAxis: {
        type: 'time',
        min: isSingle ? first - 60_000 : first,
        max: isSingle ? last + 60_000 : last,
        axisLabel: { color: ink, hideOverlap: true, formatter: (v: number) => date.format(v) },
        axisLine: { lineStyle: { color: grid } },
        splitLine: { show: true, lineStyle: { color: grid } },
      },
      yAxis: {
        type: 'value',
        name: unit === '%' ? 'Participation Rate %' : unit,
        nameLocation: 'middle',
        nameGap: element.clientWidth < 520 ? 44 : 52,
        scale: true,
        splitNumber: 6,
        nameTextStyle: { color: ink },
        axisLabel: { color: ink },
        splitLine: { lineStyle: { color: grid } },
      },
      dataZoom: [
        {
          type: 'inside',
          startValue: low,
          endValue: high,
          zoomOnMouseWheel: 'ctrl',
          moveOnMouseMove: false,
          filterMode: 'none',
        },
        {
          type: 'slider',
          startValue: low,
          endValue: high,
          left: element.clientWidth < 520 ? 55 : 60,
          right: 20,
          bottom: 16,
          height: 39,
          brushSelect: true,
          showDetail: false,
          borderColor: grid,
          backgroundColor: panel,
          handleSize: '86%',
          fillerColor: dark ? 'rgba(114,157,212,.26)' : 'rgba(105,132,170,.19)',
          dataBackground: { lineStyle: { color: '#6984aa' }, areaStyle: { color: '#8faaca' } },
          selectedDataBackground: { lineStyle: { color: '#6984aa' }, areaStyle: { color: '#8faaca' } },
        },
      ],
      series: [
        {
          name,
          type: 'line',
          data: samples,
          showSymbol: samples.length < 3,
          symbolSize: 5,
          lineStyle: { width: 1.6, color: '#6984aa' },
          itemStyle: { color: '#6984aa' },
          areaStyle: area ? { color: '#94afcd', opacity: 0.45 } : undefined,
        },
      ],
    });
  }
  draw();
  chart.on('datazoom', (event: unknown) => {
    if (isSingle) return;
    const e = event as { start?: number; end?: number; batch?: { start?: number; end?: number }[] };
    const p = e.batch?.[0] ?? e;
    if (p.start == null || p.end == null) return;
    low = first + (span * p.start) / 100;
    high = first + (span * p.end) / 100;
    updateRange(low, high);
  });
  const resize = new ResizeObserver(() => {
    chart.resize();
  });
  resize.observe(element);
  const theme = new MutationObserver(draw);
  theme.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  return {
    select,
    svg() {
      return chart.getDataURL({
        type: 'svg',
        backgroundColor: getComputedStyle(element).getPropertyValue('--surface').trim(),
      });
    },
    dispose() {
      theme.disconnect();
      resize.disconnect();
      element.removeEventListener('pointerdown', press);
      element.removeEventListener('pointermove', move);
      element.removeEventListener('pointerup', release);
      element.removeEventListener('pointercancel', release);
      box.remove();
      chart.dispose();
    },
  };
}
