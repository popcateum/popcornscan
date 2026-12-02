<script lang="ts">
  import { afterNavigate } from '$app/navigation';
  import { onMount, type ComponentProps } from 'svelte';
  import type { LayoutData } from './$types';
  import Icon from '$lib/components/Icon.svelte';
  import ChainIcon from '$lib/components/ChainIcon.svelte';
  import SearchBox from '$lib/components/SearchBox.svelte';
  import '../app.css';

  export let data: LayoutData;

  type MenuItem = { title: string; href: string; icon: ComponentProps<typeof Icon>['name']; divider?: boolean };
  const menus: { label: string; items: MenuItem[] }[] = [
    { label: 'Blockchain', items: [
      { title: 'Epochs', href: '/epochs', icon: 'clock' },
      { title: 'All Blocks', href: '/blocks', icon: 'blocks', divider: true },
      { title: 'Scheduled Blocks', href: '/scheduled', icon: 'calendar' },
      { title: 'Forked Blocks (Reorgs)', href: '/blocks?status=forked', icon: 'fork' },
      { title: 'Skipped Blocks', href: '/blocks?status=skipped', icon: 'skip' }
    ] },
    { label: 'Validators', items: [
      { title: 'Leaderboard', href: '/leaderboard', icon: 'trophy' },
      { title: 'All Validators', href: '/validators', icon: 'user' },
      { title: 'Validators Slashed', href: '/validators?status=slashed', icon: 'slashed', divider: true },
      { title: 'Beacon Deposits', href: '/deposits?kind=beacon', icon: 'deposit', divider: true },
      { title: 'Execution Requests', href: '/deposits?kind=request', icon: 'deposit' }
    ] },
    { label: 'Charts & Stats', items: [
      { title: 'Charts', href: '/statistics', icon: 'chart' },
      { title: 'Network Participation', href: '/participation', icon: 'chart' },
      { title: 'Voted Stake', href: '/participation?metric=voted', icon: 'coins' }
    ] },
    { label: 'More', items: [
      { title: 'Resource Directory', href: '/#resources', icon: 'directory' },
      { title: 'Consensus Specifications', href: 'https://github.com/ethereum/consensus-specs', icon: 'book', divider: true }
    ] }
  ];
  let menuOpen = false;
  let dark = false;
  let nav: HTMLElement;

  function closeMenus() {
    nav?.querySelectorAll<HTMLDetailsElement>('details[open]').forEach(item => item.open = false);
  }

  afterNavigate(() => {
    menuOpen = false;
    closeMenus();
  });

  onMount(() => {
    try { dark = localStorage.getItem('popcornscan-theme') === 'dark'; } catch { /* storage may be disabled */ }
    document.documentElement.dataset.theme = dark ? 'dark' : 'light';
  });

  function toggleTheme() {
    dark = !dark;
    document.documentElement.dataset.theme = dark ? 'dark' : 'light';
    try { localStorage.setItem('popcornscan-theme', dark ? 'dark' : 'light'); } catch { /* the current theme still applies */ }
  }

  function hoverMenu(event: PointerEvent, open: boolean) {
    if (event.pointerType !== 'mouse' || !window.matchMedia('(min-width: 992px) and (hover: hover)').matches) return;
    (event.currentTarget as HTMLDetailsElement).open = open;
  }

  function keepHovered(event: MouseEvent) {
    const details = (event.currentTarget as HTMLElement).closest('details');
    if (event.detail > 0 && details?.open && window.matchMedia('(min-width: 992px) and (hover: hover)').matches) event.preventDefault();
  }

  function dismiss(event: MouseEvent) {
    if (!(event.target instanceof Element) || event.target.closest('details')) return;
    closeMenus();
    if (!event.composedPath().includes(nav)) menuOpen = false;
  }

  function escape(event: KeyboardEvent) {
    if (event.key !== 'Escape') return;
    const open = nav?.querySelector<HTMLDetailsElement>('details[open]');
    if (open) {
      open.open = false;
      open.querySelector('summary')?.focus();
    } else if (menuOpen) {
      menuOpen = false;
      nav?.querySelector<HTMLButtonElement>('.menu-toggle')?.focus();
    }
  }
</script>

<svelte:head>
  <link rel="icon" href={data.branding?.favicon || '/mark.svg'} />
  <meta name="theme-color" content="#132a47" />
</svelte:head>
<svelte:document onclick={dismiss} onkeydown={escape} />

<a class="skip" href="#content">Skip to content</a>
<header>
  <div class="utility">
    <div class="container utility-inner">
      <div class="chain-strip">
        <a href="/" aria-label="Explorer home"><Icon name="home" size={15} /></a>
        <span class="rule"></span>
        <ChainIcon src={data.branding?.chainLogo} size={14} /><span class="network" title={data.network}>{data.network}</span>
        {#if data.mode === 'demo'}<span class="demo-tag">Demo</span>{/if}
        <span class="rule"></span>
        {#if data.current_epoch != null && data.current_slot != null}
          <span>Last Epoch <a href={'/epochs/' + data.current_epoch}>{data.current_epoch}</a> at Slot <a href={'/blocks/' + data.current_slot}>{data.current_slot}</a></span>
        {:else}
          <span>{data.mode === 'live' ? 'Syncing beacon data' : data.mode === 'demo' ? 'Demo snapshot' : 'Explorer offline'}</span>
        {/if}
      </div>
      <div class="top-search"><SearchBox compact /></div>
    </div>
  </div>

  <div class="nav-wrap">
    <nav class="container nav-inner" aria-label="Main navigation" bind:this={nav}>
      <a class="brand" href="/" aria-label={data.brandName + ' home'}>
        <img src={data.branding?.siteLogo || '/mark.svg'} alt="" width="38" height="38" />
        <span><strong dir="auto" title={data.brandName}>{data.brandName}</strong><small>Beacon Explorer</small></span>
      </a>
      {#if data.mode === 'demo'}<span class="mobile-mode">Demo snapshot</span>{/if}
      <button type="button" class="menu-toggle" aria-label={menuOpen ? 'Close navigation' : 'Open navigation'} aria-controls="site-links" aria-expanded={menuOpen} onclick={() => menuOpen = !menuOpen}>
        <Icon name={menuOpen ? 'close' : 'menu'} size={20} />
      </button>
      <div id="site-links" class="nav-links" class:expanded={menuOpen}>
        <a class="mobile-home" href="/">Home</a>
        {#each menus as menu}
          <details name="main-menu" onpointerenter={(e) => hoverMenu(e, true)} onpointerleave={(e) => hoverMenu(e, false)}>
            <summary onclick={keepHovered}>{menu.label} <Icon name="down" size={13} /></summary>
            <div class="dropdown">
              {#each menu.items as item}
                {#if item.divider}<hr />{/if}
                <a href={item.href} onclick={() => { closeMenus(); menuOpen = false; }}><Icon name={item.icon} size={15} /> {item.title}
                  {#if item.href.startsWith('https://')}<Icon name="external" size={12} />{/if}
                </a>
              {/each}
            </div>
          </details>
        {/each}
        <span class="nav-divider"></span>
        <a class="api-link" href="https://ethereum.github.io/beacon-APIs/" aria-label="Beacon API documentation"><Icon name="book" size={14} /> API</a>
        <span class="nav-divider"></span>
        <details name="main-menu" class="chain-menu" onpointerenter={(e) => hoverMenu(e, true)} onpointerleave={(e) => hoverMenu(e, false)}>
          <summary onclick={keepHovered} aria-label="Network explorers" title="Network explorers"><ChainIcon src={data.branding?.chainLogo} size={19} /><span>Explorers</span></summary>
          <div class="dropdown">
            <a href={data.networkExplorerUrl}>
              <ChainIcon src={data.branding?.chainLogo} size={15} /><span class="chain-name">{data.network} Explorer</span>
              {#if data.networkExplorerUrl !== '/'}<Icon name="external" size={12} />{/if}
            </a>
            <a href="https://etherscan.io">ETH Mainnet Explorer <Icon name="external" size={12} /></a>
          </div>
        </details>
      </div>
    </nav>
  </div>
</header>

<div id="content"><slot /></div>

<footer>
  <div class="container">
    <div class="footer-tools">
      {#if data.branding?.displayName || !['POP', 'ETH'].includes(data.currencySymbol)}
        <span class="powered"><ChainIcon src={data.branding?.chainLogo} size={17} /> Powered by {data.network}</span>
      {:else if data.currencySymbol === 'POP'}
        <a href="https://popcateum.org" class="powered"><ChainIcon src={data.branding?.chainLogo} size={17} /> Powered by Popcateum</a>
      {:else}
        <a href="https://ethereum.org" class="powered"><ChainIcon src={data.branding?.chainLogo} size={17} /> Powered by Ethereum</a>
      {/if}
      <button class="theme" type="button" aria-label={dark ? 'Switch to light theme' : 'Switch to dark theme'} title={dark ? 'Switch to light theme' : 'Switch to dark theme'} onclick={toggleTheme}>
        <Icon name={dark ? 'sun' : 'moon'} />
      </button>
    </div>
    <div class="footer-base">
      <span>{data.brandName} <span class="footer-rule">|</span> Independent beacon chain explorer</span>
      <div class="footer-links"><a href="/#resources"><Icon name="directory" size={13} /> Resources</a><a href="https://ethereum.github.io/beacon-APIs/"><Icon name="book" size={13} /> Beacon API</a><a href="https://github.com/ethereum/consensus-specs"><Icon name="external" size={12} /> Consensus Specs</a><a href="/admin" data-sveltekit-reload data-sveltekit-preload-data="off"><Icon name="user" size={13} /> Administration</a></div>
    </div>
  </div>
</footer>

<style>
  .skip { position: fixed; z-index: 50; top: -55px; left: 8px; padding: 7px 14px; background: var(--surface); }
  .skip:focus { top: 5px; }
  header { position: relative; z-index: 5; }
  .utility { position: fixed; inset: 0 0 auto; z-index: 11; background: #132a47; }
  .utility-inner { min-height: 40.6px; display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
  .chain-strip { display: flex; align-items: center; gap: 4px; white-space: nowrap; font-size: .81rem; color: #bfcee1; }
  .chain-strip a, .chain-strip .network { color: #fff; }
  .chain-strip > a { display: inline-flex; }
  .rule { width: 1px; height: 12px; background: #72839a; margin: 0 4px; }
  .demo-tag { margin-inline: 2px 1px; padding: 0 5px; color: #c9dbf1; background: #244363; border-radius: 3px; font-size: .7rem; }
  .mobile-mode { display: none; }
  .network { max-width: 22vw; overflow: hidden; text-overflow: ellipsis; }
  .top-search { width: calc((100% - 60px) / 3); }
  .nav-wrap { margin-top: 41.6px; background: var(--surface); box-shadow: 0 1px 10px rgb(87 110 140 / .10); }
  .nav-inner, .nav-links, summary { display: flex; align-items: center; }
  .nav-inner { justify-content: space-between; min-height: 73.6px; gap: 12px; }
  .brand { display: inline-flex; align-items: center; gap: 8px; min-width: 0; max-width: calc(100% - 3rem); color: var(--ink); line-height: 1.06; padding-block: .4rem; }
  .brand img { flex: none; object-fit: contain; }
  .brand span { min-width: 0; }
  .brand:hover { text-decoration: none; }
  .brand strong { display: block; font-size: 1.35rem; font-weight: 700; letter-spacing: -.055em; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .brand small { font-size: .65rem; font-weight: 600; letter-spacing: .012em; }
  .nav-links { gap: 0; }
  .mobile-home { display: none; }
  .api-link { display: flex; align-items: center; gap: 5px; font-size: .875rem; color: var(--muted); padding-inline: 9px; }
  details { position: relative; }
  summary { color: var(--muted); cursor: pointer; list-style: none; font-size: 1rem; gap: 8px; padding: 24px 14.3px; border-radius: 5px; }
  summary::-webkit-details-marker { display: none; }
  summary:hover, details[open] summary { color: var(--link); }
  details[open] summary :global(svg:last-child) { transform: rotate(180deg); }
  .dropdown { min-width: 230px; position: absolute; top: calc(100% - 2px); padding: 12px 0; background: var(--surface); border: 1px solid var(--line); border-top: 2px solid var(--link); border-radius: 0 0 4px 4px; box-shadow: 0 12px 15px rgb(127 150 174 / .10); z-index: 4; }
  .dropdown a { display: flex; align-items: center; gap: 8px; white-space: nowrap; padding: 8px 20px; color: var(--muted); font-size: .875rem; }
  .dropdown hr { border: 0; border-top: 1px solid var(--line); margin: 8px 0; }
  .dropdown a:hover { background: var(--soft); color: var(--link); text-decoration: none; }
  .nav-divider { display: block; height: 20px; width: 1px; background: var(--line); margin-inline: 9px 12px; }
  .chain-menu summary { padding: 5px; background: var(--tint); color: var(--link); }
  .chain-menu summary span { display: none; }
  .chain-menu .dropdown, details:nth-last-of-type(2) .dropdown { right: 0; }
  .chain-name { max-width: min(22rem, 60vw); text-overflow: ellipsis; overflow: hidden; }
  .menu-toggle, .theme { background: var(--soft); color: var(--muted); border: 1px solid var(--line); border-radius: 5px; display: grid; place-items: center; width: 34px; height: 34px; }
  .menu-toggle { display: none; }
  #content { min-height: 58vh; }
  footer { background: var(--footer); margin-top: 2.5rem; padding: 24px 0 16px; }
  .footer-tools, .footer-base { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .powered { display: inline-flex; align-items: center; gap: 8px; min-width: 0; overflow-wrap: anywhere; color: var(--ink); line-height: 1.4; }
  .theme { width: 28px; height: 28px; border: 0; background: var(--line); }
  .footer-base { border-top: 1px solid var(--line); margin-top: 16px; padding-top: 16px; color: var(--muted); font-size: .8rem; overflow-wrap: anywhere; }
  .footer-links { display: flex; flex-wrap: wrap; }
  .footer-base a { display: inline-flex; align-items: center; gap: 4px; color: var(--muted); margin-right: 14px; }
  .footer-base a:last-child { margin-right: 0; }
  .footer-rule { padding: 0 4px; }
  @media (max-width: 991px) {
    .nav-inner { flex-wrap: wrap; min-height: 66px; }
    .api-link { padding: 8px 2px; }
    .footer-base { align-items: flex-start; flex-direction: column; gap: 0; }
    .menu-toggle { display: grid; border-radius: 50%; border: 0; background: var(--line); width: 36px; height: 36px; }
    .mobile-home { display: block; color: var(--muted); padding: 6px 2px; }
    .nav-links { display: none; width: 100%; padding-bottom: 12px; }
    .nav-links.expanded { display: block; }
    summary { justify-content: space-between; padding: 10px 2px; }
    .dropdown { position: static; box-shadow: none; background: var(--soft); border: 0; }
    .nav-divider { height: 1px; width: 100%; margin: 6px 0; }
    .chain-menu summary { background: transparent; justify-content: start; padding: 9px 2px; }
    .chain-menu summary span { display: inline; }
    .top-search { width: calc(50% - 15px); }
  }
  @media (max-width: 767px) {
    .chain-strip { display: none; }
    .mobile-mode { display: block; margin-left: auto; font-size: .76rem; color: var(--muted); }
    .top-search { width: 100%; }
    .utility-inner { min-height: 40.6px; }
    .nav-wrap { margin-top: 41.6px; }
    .footer-base { align-items: flex-start; flex-direction: column; }
    .powered { margin-bottom: 1rem; }
  }
</style>
