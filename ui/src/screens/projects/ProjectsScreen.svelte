<script lang="ts">
  import { onMount } from "svelte";
  import Button from "../../components/Button.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import Switch from "../../components/Switch.svelte";
  import { MESSAGES } from "../../constants/messages";
  import { PROJECTS_COPY, PROJECTS_TAB_OPTIONS } from "../../constants/projects";
  import { ProjectDraft } from "../../services/ProjectDraft";
  import type { ProjectsStore } from "../../stores/ProjectsStore";
  import type { TagsStore } from "../../stores/TagsStore";
  import type { ProjectDraftState, ProjectsTab } from "../../types/projects";
  import ProjectDialog from "./ProjectDialog.svelte";
  import ProjectsTable from "./ProjectsTable.svelte";
  import TagsPanel from "./TagsPanel.svelte";

  let { projects, tags }: { projects: ProjectsStore; tags: TagsStore } = $props();

  const page = $derived(projects.page);
  const showArchived = $derived(projects.showArchived);
  let tab = $state<ProjectsTab>("projects");
  let draft = $state<ProjectDraftState | null>(null);

  onMount(() => {
    void projects.load();
    void tags.load();
  });

  /** The dialog's message: the inline refusal, or a generic one when the store already toasted. */
  async function save(state: ProjectDraftState): Promise<string | null> {
    const outcome = await projects.save(state.id, ProjectDraft.input(state));
    if (outcome.kind === "saved") return null;
    return outcome.kind === "inline" ? outcome.message : MESSAGES.somethingWrong;
  }
</script>

<div class="head">
  <div class="title">
    <h1 class="h">{PROJECTS_COPY.title}</h1>
    <Segmented
      options={PROJECTS_TAB_OPTIONS}
      value={tab}
      onchange={(next) => (tab = next)}
      ariaLabel={PROJECTS_COPY.tabsLabel}
    />
  </div>
  {#if tab === "projects"}
    <div class="controls">
      <Switch
        compact
        label={PROJECTS_COPY.showArchived}
        checked={$showArchived}
        onchange={(on) => projects.setShowArchived(on)}
      />
      <Button variant="primary" onclick={() => (draft = ProjectDraft.blank($page.next_color))}>
        {PROJECTS_COPY.newProject}
      </Button>
    </div>
  {/if}
</div>

{#if tab === "projects"}
  <ProjectsTable
    rows={$page.rows}
    onedit={(row) => (draft = ProjectDraft.fromRow(row))}
    onarchive={(row) => projects.toggleArchived(row)}
    ondelete={(row) => projects.remove(row)}
  />
{:else}
  <TagsPanel {tags} />
{/if}

{#if draft}
  <ProjectDialog {draft} palette={$page.palette} onsave={save} onclose={() => (draft = null)} />
{/if}

<style>
  .head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .title,
  .controls {
    display: flex;
    align-items: center;
    gap: 20px;
    flex-wrap: wrap;
  }
  .controls {
    gap: 10px;
  }
  h1 {
    font-size: 24px;
  }
</style>
