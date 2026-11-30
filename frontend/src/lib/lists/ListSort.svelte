<script lang="ts">
  import { page } from '$app/state';
  import { listHref } from './display';

  let {
    label,
    active = true,
    direction,
    first = 'asc',
    sort = null,
  }: {
    label: string;
    active?: boolean;
    direction: 'asc' | 'desc';
    first?: 'asc' | 'desc';
    sort?: string | null;
  } = $props();
  const next = $derived(active ? (direction === 'asc' ? 'desc' : 'asc') : first);
</script>

<th aria-sort={active ? (direction === 'asc' ? 'ascending' : 'descending') : 'none'}>
  <a
    class="list-sort"
    href={listHref(page.url, { sort, order: next, page: 1 })}
    title={'Sort ' + label + ' ' + (next === 'asc' ? 'ascending' : 'descending')}
  >
    {label}<span aria-hidden="true">
      <b class:current={active && direction === 'asc'}>▴</b><b class:current={active && direction === 'desc'}>
        ▾
      </b>
    </span>
  </a>
</th>

<style>
  .list-sort {
    color: inherit;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.35rem;
  }
  .list-sort span {
    display: flex;
    line-height: 1;
    font-size: 0.72rem;
  }
  .list-sort b {
    font-weight: 500;
    opacity: 0.35;
  }
  .list-sort .current {
    opacity: 0.9;
  }
</style>
