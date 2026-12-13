<script lang="ts">
  import { RECENT_DAYS_STEP } from "../../constants/tracker";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import EntryRow from "./EntryRow.svelte";

  let { tracker }: { tracker: TrackerStore } = $props();

  const recent = $derived(tracker.recent);
</script>

{#if $recent}
  {#if $recent.days.length === 0}
    <div class="card empty">
      No time in the last {$recent.day_count} days. Start the timer or add time by hand.
    </div>
  {/if}
  {#each $recent.days as day (day.date)}
    <div class="card day">
      <div class="head">
        <span class="label">{day.label}</span>
        <span class="lbl">Total <span class="mono total">{day.total_label}</span></span>
      </div>
      {#each day.entries as entry (entry.id)}
        <EntryRow
          {entry}
          oncontinue={() => void tracker.continueEntry(entry)}
          onedit={() => tracker.openEdit(entry)}
          ondelete={() => void tracker.deleteEntry(entry)}
        />
      {/each}
    </div>
  {/each}
  {#if $recent.has_more}
    <button type="button" class="btn more" onclick={() => void tracker.showMore()}>
      Show {RECENT_DAYS_STEP} more days
    </button>
  {/if}
{/if}

<style>
  .empty {
    padding: 28px;
    text-align: center;
    color: var(--muted);
  }
  .day {
    overflow: hidden;
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 142px 10px 16px;
    background: var(--raise);
    font-size: 13px;
  }
  .label {
    font-weight: 600;
  }
  .total {
    color: var(--text);
    margin-left: 4px;
  }
  .more {
    align-self: center;
  }
</style>
