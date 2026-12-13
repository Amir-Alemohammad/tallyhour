<script lang="ts">
  import type { HourSlotView } from "../../types/generated/HourSlotView";

  let { hours }: { hours: HourSlotView[] } = $props();
</script>

<div class="gutter">
  {#each hours as hour (hour.from)}
    <div class="hour mono">{hour.from}</div>
  {/each}
</div>

<style>
  .gutter {
    width: 52px;
    flex: none;
    padding-top: 34px;
  }
  .hour {
    height: 40px;
    font-size: 11px;
    color: var(--muted);
  }
</style>
