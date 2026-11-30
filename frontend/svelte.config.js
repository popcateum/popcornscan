import adapter from '@sveltejs/adapter-node';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

export default {
  preprocess: vitePreprocess(),
  kit: {
    adapter: adapter(),
    // OAuth clients post URL-encoded grants without a browser Origin. hooks.server.ts
    // checks every other write against its origin before it reaches a route.
    csrf: { trustedOrigins: ['*'] }
  }
};
