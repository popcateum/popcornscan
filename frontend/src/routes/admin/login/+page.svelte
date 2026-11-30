<script lang="ts">
  import Icon from '$lib/components/Icon.svelte';
  import { page } from '$app/state';
  import { enhance } from '$app/forms';
  import type { ActionData, PageData } from './$types';
  let { data, form }: { data: PageData; form: ActionData } = $props();
</script>

<svelte:head><title>Admin sign in | {data.brandName}</title></svelte:head>
<section class="admin-auth adm-card">
  <span class="adm-icon"><Icon name="user" size={22} /></span>
  <h1>Administrator sign in</h1>
  <p class="adm-muted">Sign in to manage the explorer and its agent connections.</p>
  {#if page.url.searchParams.get('created')}<p class="adm-success" role="status">
      Account created. You can sign in now.
    </p>{/if}
  <form method="POST" class="adm-form" use:enhance>
    <label>Login<input name="login" autocomplete="username" required maxlength="64" /></label>
    <label>
      Password<input name="password" type="password" autocomplete="current-password" required />
    </label>
    {#if form?.issue}<p class="adm-error" role="alert">{form.issue}</p>{/if}
    <button class="adm-primary">Sign in</button>
  </form>
  <a class="adm-subtle" href="/admin/setup">Use an invitation</a>
</section>
