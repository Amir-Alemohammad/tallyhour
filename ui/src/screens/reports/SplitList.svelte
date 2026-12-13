<script lang="ts">
  import { SPLIT_TOP } from "../../constants/reports";
  import type { GroupView } from "../../types/generated/GroupView";

  let { title, groups }: { title: string; groups: GroupView[] } = $props();

  const top = $derived(groups.slice(0, SPLIT_TOP));
</script>

<div class="card split">
  <span class="title">{title}</span>
  {#each top as group (group.key)}
    <div>
      <div class="row">
        <span class="name">
          <span class="dot" style:background={group.color}></span><span class="text">
            {group.name}
          </span>
        </span>
        <span class="mono">{group.share}</span>
      </div>
      <div class="track">
        <div class="fill" style:width={group.share} style:background={group.color}></div>
      </div>
    </div>
  {/each}
</div>

<style>
  .split {
    flex: 1 1 280px;
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    min-width: 0;
  }
  .title {
    font-weight: 600;
  }
  .row {
    display: flex;
    justify-content: space-between;
    gap: 8px;
    font-size: 13px;
  }
  .name {
    display: inline-flex;
    gap: 8px;
    align-items: center;
    min-width: 0;
  }
  .text {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .track {
    height: 6px;
    border-radius: 3px;
    background: var(--raise);
    margin-top: 6px;
  }
  .fill {
    height: 100%;
    border-radius: 3px;
  }
</style>
