<script lang="ts">
  import Popover from "../../components/Popover.svelte";
  import type { ProjectView } from "../../types/generated/ProjectView";

  let {
    open,
    onclose,
    projects,
    selectedId,
    onpick,
    oncreate,
  }: {
    open: boolean;
    onclose: () => void;
    projects: ProjectView[];
    selectedId: number | null;
    onpick: (project: ProjectView | null) => void;
    oncreate: (name: string) => void;
  } = $props();

  let query = $state("");

  const needle = $derived(query.trim().toLowerCase());
  const matches = $derived(projects.filter((p) => p.name.toLowerCase().includes(needle)));
  const canCreate = $derived(
    needle !== "" && !projects.some((p) => p.name.toLowerCase() === needle),
  );

  $effect(() => {
    if (!open) query = "";
  });

  function finish(action: () => void) {
    action();
    onclose();
  }
</script>

<Popover {open} {onclose} ariaLabel="Choose a project" width="320px">
  <input
    class="search"
    aria-label="Find or create project"
    placeholder="Find or create project…"
    data-autofocus
    bind:value={query}
  />
  <button type="button" class="row none hoverable" onclick={() => finish(() => onpick(null))}>
    No project
  </button>
  {#each matches as project (project.id)}
    <button
      type="button"
      class="row hoverable"
      class:on={project.id === selectedId}
      onclick={() => finish(() => onpick(project))}
    >
      <span class="dot" style:background={project.color}></span>
      <span class="name">{project.name}</span>
    </button>
  {/each}
  {#if canCreate}
    <button
      type="button"
      class="row create hoverable"
      onclick={() => finish(() => oncreate(query.trim()))}
    >
      + Create “{query.trim()}”
    </button>
  {/if}
</Popover>

<style>
  .search {
    width: 100%;
    margin-bottom: 6px;
    box-sizing: border-box;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 9px 10px;
    min-height: 40px;
    border-radius: 7px;
    text-align: left;
  }
  .none {
    color: var(--muted);
    min-height: 38px;
  }
  .on {
    background: var(--soft);
  }
  .name {
    flex: 1;
    font-weight: 600;
  }
  .create {
    margin-top: 4px;
    border-radius: 0;
    border-top: 1px solid var(--line);
    color: var(--accent);
    font-weight: 600;
  }
</style>
