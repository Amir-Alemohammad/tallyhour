<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Icon from "../../components/Icon.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import { ENTRY_MODES } from "../../constants/modes";
  import { DurationText } from "../../services/DurationText";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { Ticker } from "../../stores/Ticker";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import ManualFields from "./ManualFields.svelte";
  import ProjectPopover from "./ProjectPopover.svelte";
  import TagPopover from "./TagPopover.svelte";

  let {
    tracker,
    catalog,
    ticker,
  }: { tracker: TrackerStore; catalog: CatalogStore; ticker: Ticker } = $props();

  const draft = $derived(tracker.draft);
  const running = $derived(tracker.running);
  const mode = $derived(tracker.mode);
  const projects = $derived(catalog.projects);
  const tags = $derived(catalog.tags);
  const now = $derived(ticker.now);

  let projectOpen = $state(false);
  let tagsOpen = $state(false);
  // While the input has focus it shows what the user typed, so a reload cannot overwrite it.
  let typing = $state<string | null>(null);

  const activeProjects = $derived($projects.filter((p) => !p.archived));
  const project = $derived($projects.find((p) => p.id === $draft.project_id) ?? null);
  const elapsed = $derived($running ? DurationText.hms($now - $running.start_utc_ms) : "0:00:00");

  async function createProject(name: string) {
    const created = await catalog.createProject(name);
    if (created) await tracker.setProject(created);
  }

  async function createTag(name: string) {
    const created = await catalog.createTag(name);
    if (created && !$draft.tag_ids.includes(created.id)) await tracker.toggleTag(created.id);
  }

  async function submitFromKeyboard(event: KeyboardEvent) {
    if (event.key !== "Enter") return;
    await tracker.setDescription((event.currentTarget as HTMLInputElement).value);
    if ($running === null && $mode === "timer") await tracker.start();
  }
</script>

<div class="card timer">
  <input
    class="desc"
    aria-label="What are you working on?"
    placeholder="What are you working on?"
    value={typing ?? $draft.description}
    onfocus={(event) => (typing = event.currentTarget.value)}
    oninput={(event) => (typing = event.currentTarget.value)}
    onblur={() => (typing = null)}
    onchange={(event) => void tracker.setDescription(event.currentTarget.value)}
    onkeydown={submitFromKeyboard}
  />
  <div class="pk">
    <button type="button" class="btn quiet" onclick={() => (projectOpen = !projectOpen)}>
      <span class="dot" style:background={project?.color ?? "var(--line)"}></span>
      <span class="pname" style:color={project ? "var(--text)" : "var(--muted)"}>
        {project?.name ?? "Project"}
      </span>
      <Icon name="chevron" size={14} />
    </button>
    <ProjectPopover
      open={projectOpen}
      onclose={() => (projectOpen = false)}
      projects={activeProjects}
      selectedId={$draft.project_id}
      onpick={(picked) => void tracker.setProject(picked)}
      oncreate={createProject}
    />
  </div>
  <div class="pk">
    <button
      type="button"
      class="btn quiet"
      aria-label="Tags"
      title="Tags"
      style:color={$draft.tag_ids.length > 0 ? "var(--accent)" : "var(--muted)"}
      onclick={() => (tagsOpen = !tagsOpen)}
    >
      <Icon name="tag" />{$draft.tag_ids.length > 0 ? $draft.tag_ids.length : ""}
    </button>
    <TagPopover
      open={tagsOpen}
      onclose={() => (tagsOpen = false)}
      tags={$tags}
      selectedIds={$draft.tag_ids}
      ontoggle={(id) => void tracker.toggleTag(id)}
      oncreate={createTag}
    />
  </div>
  <button
    type="button"
    class="btn quiet bill"
    aria-label="Billable"
    title="Billable"
    aria-pressed={$draft.billable}
    style:color={$draft.billable ? "var(--accent)" : "var(--muted)"}
    onclick={() => void tracker.toggleBillable()}
  >
    $
  </button>
  {#if $mode === "timer"}
    <span class="mono clock">{elapsed}</span>
    <Button
      variant={$running ? "stop" : "primary"}
      class="run"
      onclick={() => void ($running ? tracker.stop() : tracker.start())}
    >
      {$running ? "Stop" : "Start"}
    </Button>
    {#if $running}
      <IconButton
        label="Discard running entry"
        tone="destructive"
        icon="trash"
        onclick={() => void tracker.discard()}
      />
    {/if}
  {:else}
    <ManualFields {tracker} />
  {/if}
  <Segmented
    appearance="icon"
    ariaLabel="Entry mode"
    options={ENTRY_MODES}
    value={$mode}
    onchange={(value) => tracker.setMode(value)}
  />
</div>

<style>
  .timer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    padding: 10px 10px 10px 14px;
  }
  .desc {
    flex: 1 1 240px;
    border-color: transparent;
    background: transparent;
    font-size: 15px;
  }
  .quiet {
    border-color: transparent;
  }
  /* The bar's pickers keep the plain button padding, as in the mockup. */
  .pk > .quiet {
    padding: 0 14px;
  }
  .pname {
    font-weight: 600;
  }
  .bill {
    font-weight: 700;
    font-size: 16px;
  }
  .clock {
    font-size: 22px;
    font-weight: 600;
    min-width: 112px;
    text-align: right;
  }
  .timer :global(.run) {
    min-width: 96px;
  }
</style>
