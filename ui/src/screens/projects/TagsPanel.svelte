<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Card from "../../components/Card.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import { PROJECTS_COPY } from "../../constants/projects";
  import type { TagsStore } from "../../stores/TagsStore";

  let { tags }: { tags: TagsStore } = $props();

  const rows = $derived(tags.rows);
  let name = $state("");
  let adding = false;

  async function add() {
    if (adding) return;
    adding = true;
    try {
      if (await tags.add(name)) name = "";
    } finally {
      adding = false;
    }
  }
</script>

<div class="add">
  <input
    class="name"
    placeholder={PROJECTS_COPY.newTagPlaceholder}
    aria-label={PROJECTS_COPY.newTagLabel}
    bind:value={name}
    onkeydown={(event) => event.key === "Enter" && add()}
  />
  <Button variant="primary" onclick={add}>{PROJECTS_COPY.addTag}</Button>
</div>
<Card padding="16px">
  <div class="chips">
    {#each $rows as tag (tag.id)}
      <span class="btn chip">
        {tag.name}
        <span class="lbl">{tag.entry_count}</span>
        <IconButton
          label="Delete tag {tag.name}"
          tone="destructive"
          icon="close"
          size="sm"
          onclick={() => tags.remove(tag)}
        />
      </span>
    {:else}
      <span class="empty">{PROJECTS_COPY.noTags}</span>
    {/each}
  </div>
</Card>

<style>
  .add {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .name {
    width: 260px;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chip {
    padding: 0 4px 0 14px;
    gap: 6px;
  }
  .empty {
    color: var(--muted);
    font-size: 13px;
  }
</style>
