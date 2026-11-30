<script lang="ts">
  import { page } from '$app/state';
  import type { ComponentProps } from 'svelte';
  import type { LayoutProps } from './$types';
  import Icon from '$lib/components/Icon.svelte';
  import '$lib/admin/console.css';

  let { data, children }: LayoutProps = $props();
  let expanded = $state(false);
  const sections: { href: string; label: string; icon: ComponentProps<typeof Icon>['name'] }[] = [
    { href: '/admin', label: 'Overview', icon: 'home' },
    { href: '/admin/branding', label: 'Branding', icon: 'directory' },
    { href: '/admin/settings', label: 'Network & RPC', icon: 'eth' },
    { href: '/admin/ai', label: 'Agent connections', icon: 'fork' },
    { href: '/admin/proposals', label: 'Change proposals', icon: 'blocks' },
    { href: '/admin/team', label: 'Administrators', icon: 'user' },
    { href: '/admin/audit', label: 'Activity log', icon: 'clock' }
  ];
  const authPage = $derived(['/admin/login', '/admin/setup'].includes(page.url.pathname));
  const menu = $derived(sections.filter(item => item.href === '/admin' || data.staff?.role === 'owner' ||
    (item.href === '/admin/proposals' && data.staff?.role === 'reviewer')));
</script>

<svelte:head><meta name="robots" content="noindex, nofollow" /></svelte:head>
{#if authPage || !data.staff}
  <main class="adm-container auth-wrap">{@render children()}</main>
{:else}
  <main class="container adm-container">
    <div class="adm-top">
      <div><Icon name="directory" size={19} /><strong>Administration</strong></div>
      <a href="/">View explorer ↗</a>
    </div>
    <div class="adm-shell">
      <aside class="adm-side">
        <button type="button" class="adm-mobile" aria-expanded={expanded}
          aria-controls="admin-nav" onclick={() => expanded = !expanded}>
          <Icon name="menu" size={16} /> Administration menu <Icon name="down" size={15} />
        </button>
        <nav id="admin-nav" aria-label="Administration" class:expanded>
          {#each menu as item}
            <a href={item.href} aria-current={page.url.pathname === item.href || (item.href !== '/admin' && page.url.pathname.startsWith(item.href + '/')) ? 'page' : undefined}
              onclick={() => expanded = false}>
              <Icon name={item.icon} size={16} />{item.label}
            </a>
          {/each}
          <div class="adm-account">
            <Icon name="user" size={15} /><span>{data.staff.login}<small>{data.staff.role}</small></span>
            <form action="/admin/logout" method="POST"><button>Sign out</button></form>
          </div>
        </nav>
      </aside>
      <div class="adm-content">{@render children()}</div>
    </div>
  </main>
{/if}
