<script lang="ts">
  import { autoUpdate, computePosition, flip, offset, shift } from '@floating-ui/dom';

  let { label, hint }: { label: string; hint: string } = $props();
  const id = $props.id();
  let trigger: HTMLButtonElement;
  let tooltip: HTMLSpanElement;
  let open = $state(false);
  let side = $state<string>();

  $effect(() => {
    if (!open) return;
    return autoUpdate(trigger, tooltip, async () => {
      const { x, y, placement } = await computePosition(trigger, tooltip, {
        strategy: 'fixed',
        placement: 'top',
        middleware: [offset(6), flip({ padding: 8 }), shift({ padding: 8 })]
      });
      const anchor = trigger.getBoundingClientRect();
      tooltip.style.left = x + 'px';
      tooltip.style.top = y + 'px';
      tooltip.style.setProperty('--arrow-x', (anchor.left + anchor.width / 2 - x) + 'px');
      side = placement;
    });
  });
</script>

<span
  class="field-help"
  role="none"
  onpointerenter={(event) => { if (event.pointerType !== 'touch') tooltip.showPopover(); }}
  onpointerleave={(event) => {
    if (event.pointerType !== 'touch' && !trigger.matches(':focus-visible')) tooltip.hidePopover();
  }}
>
  <button
    class="scan-help"
    bind:this={trigger}
    type="button"
    popovertarget={id}
    aria-label={'About ' + label}
    aria-describedby={id}
    onfocus={() => { if (trigger.matches(':focus-visible')) tooltip.showPopover(); }}
    onblur={() => tooltip.hidePopover()}
  >?</button>
  <span
    bind:this={tooltip}
    {id}
    role="tooltip"
    popover="auto"
    data-side={side}
    onbeforetoggle={() => { side = undefined; }}
    ontoggle={(event) => { open = event.newState === 'open'; }}
  >{hint}</span>
</span>

<style>
  .field-help {
    display: inline-flex;
    margin-right: .48rem;
    vertical-align: .05rem;
  }
  .scan-help {
    position: relative;
    display: inline-grid;
    place-items: center;
    width: .83rem;
    height: .83rem;
    padding: 0;
    border: 1px solid currentColor;
    border-radius: 50%;
    background: transparent;
    color: var(--muted);
    font: 500 .61rem/1 Arial, sans-serif;
    cursor: default;
  }
  .scan-help::before {
    content: '';
    position: absolute;
    inset: -6px;
    border-radius: 50%;
  }
  [role='tooltip'] {
    position: fixed;
    inset: auto;
    margin: 0;
    width: max-content;
    max-width: min(17rem, calc(100vw - 16px));
    padding: .45rem .65rem;
    border: 0;
    border-radius: .3rem;
    background: var(--ink);
    color: var(--canvas);
    box-shadow: var(--shadow);
    font-size: .8125rem;
    line-height: 1.45;
    overflow: visible;
    overflow-wrap: anywhere;
    cursor: default;
  }
  [role='tooltip']:not([data-side]) { visibility: hidden; }
  [role='tooltip']::before, [role='tooltip']::after {
    position: absolute;
    content: '';
  }
  /* Bridge the gap so the pointer can move from the icon onto the explanation. */
  [role='tooltip']::before { left: 0; right: 0; height: 6px; }
  [role='tooltip']::after {
    left: clamp(6px, var(--arrow-x), calc(100% - 6px));
    width: 8px;
    height: 8px;
    background: inherit;
    transform: translate(-50%, -50%) rotate(45deg);
  }
  [data-side='top']::before, [data-side='top']::after { top: 100%; }
  [data-side='bottom']::before { bottom: 100%; }
  [data-side='bottom']::after { top: 0; }
</style>
