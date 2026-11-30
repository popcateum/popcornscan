<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { replaceState } from '$app/navigation';
  import { page } from '$app/state';
  import Icon from '$lib/components/Icon.svelte';
  import type { ActionData, PageData } from './$types';
  let { data, form }: { data: PageData; form: ActionData } = $props();
  let invitation = $state('');
  onMount(async () => {
    if (location.hash) {
      invitation = location.hash.slice(1);
      await tick();
      replaceState(location.pathname + location.search, page.state);
    }
  });
</script>

<svelte:head><title>Administrator setup | {data.brandName}</title></svelte:head>
<section class="admin-auth adm-card">
  <span class="adm-icon"><Icon name="user" size={22} /></span>
  <h1>Set up your account</h1>
  <p class="adm-muted">
    Use your invitation link or the code from the server bootstrap command.
  </p>
  <form method="POST" class="adm-form">
    <label>
      Invitation code<input name="invitation" bind:value={invitation} autocomplete="off" required />
    </label>
    <label>
      Login<input name="login" minlength="2" maxlength="64" required autocomplete="username" />
    </label>
    <label>
      Password<input
        type="password"
        name="password"
        minlength="12"
        maxlength="256"
        placeholder="At least 12 characters"
        required
        autocomplete="new-password"
      />
    </label>
    {#if form?.issue}<p class="adm-error" role="alert">{form.issue}</p>{/if}
    <button class="adm-primary" disabled={!invitation.trim()}>Create account</button>
  </form>
  <a class="adm-subtle" href="/admin/login">Back to sign in</a>
</section>
