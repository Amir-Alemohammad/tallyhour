<script lang="ts">
  import Popover from "../../components/Popover.svelte";
  import type { TagView } from "../../types/generated/TagView";

  let {
    open,
    onclose,
    tags,
    selectedIds,
    ontoggle,
    oncreate,
  }: {
    open: boolean;
    onclose: () => void;
    tags: TagView[];
    selectedIds: number[];
    ontoggle: (id: number) => void;
    oncreate: (name: string) => Promise<void>;
  } = $props();

  let name = $state("");

  async function add() {
    const trimmed = name.trim();
    if (trimmed === "") return;
    await oncreate(trimmed);
    name = "";
  }
</script>

<Popover {open} {onclose} ariaLabel="Choose tags" width="260px">
  {#each tags as tag (tag.id)}
    {@const on = selectedIds.includes(tag.id)}
    <button type="button" class="row hoverable" class:on onclick={() => ontoggle(tag.id)}>
      <span class="mark">{on ? "✓" : ""}</span>
      {tag.name}
    </button>
  {/each}
  <div class="new">
    <input
      aria-label="New tag"
      placeholder="New tag"
      bind:value={name}
      onkeydown={(event) => event.key === "Enter" && void add()}
    />
    <button type="button" class="btn" onclick={() => void add()}>Add</button>
  </div>
</Popover>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 8px 10px;
    min-height: 38px;
    border-radius: 7px;
    text-align: left;
  }
  .on {
    background: var(--soft);
  }
  .mark {
    width: 16px;
    color: var(--accent);
    font-weight: 700;
  }
  .new {
    display: flex;
    gap: 6px;
    margin-top: 6px;
    border-top: 1px solid var(--line);
    padding-top: 8px;
  }
  .new input {
    flex: 1;
    min-width: 0;
  }
</style>
