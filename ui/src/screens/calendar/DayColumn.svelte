<script lang="ts">
  import { CalendarCopy } from "../../services/CalendarCopy";
  import { CalendarLayout } from "../../services/CalendarLayout";
  import { CalendarLive } from "../../services/CalendarLive";
  import type { CalendarBlockView } from "../../types/generated/CalendarBlockView";
  import type { CalendarDayView } from "../../types/generated/CalendarDayView";
  import type { HourSlotView } from "../../types/generated/HourSlotView";
  import CalendarBlock from "./CalendarBlock.svelte";

  let {
    day,
    hours,
    windowMinutes,
    asOfMs,
    nowMs,
    onadd,
    onopen,
  }: {
    day: CalendarDayView;
    hours: HourSlotView[];
    windowMinutes: number;
    asOfMs: number;
    nowMs: number;
    onadd: (day: CalendarDayView, slot: HourSlotView) => void;
    onopen: (block: CalendarBlockView) => void;
  } = $props();
</script>

<div class="day">
  <div class="head">
    <span class="name" class:today={day.today}>{day.label}</span>
    <span class="total mono">{CalendarLive.dayTotal(day, nowMs)}</span>
  </div>
  <div class="body" style:height="{CalendarLayout.gridHeight(windowMinutes)}px">
    {#each hours as slot (slot.from)}
      <button
        type="button"
        class="slot"
        aria-label={CalendarCopy.slotAria(day.long_label, slot.from)}
        onclick={() => onadd(day, slot)}
      ></button>
    {/each}
    {#each day.blocks as block (block.entry.id)}
      <CalendarBlock
        {block}
        style={CalendarLayout.blockStyle(block, CalendarLive.height(block, asOfMs, nowMs))}
        {onopen}
      />
    {/each}
  </div>
</div>

<style>
  .day {
    flex: 1;
    min-width: 0;
    border-left: 1px solid var(--line);
  }
  .head {
    height: 34px;
    text-align: center;
    font-size: 12px;
    font-weight: 600;
  }
  .name {
    color: var(--muted);
  }
  .name.today {
    color: var(--accent);
  }
  .total {
    color: var(--text);
  }
  .body {
    position: relative;
  }
  .slot {
    display: block;
    width: 100%;
    height: 40px;
    border-top: 1px solid var(--line);
  }
  .slot:hover {
    background: var(--raise);
  }
  .slot:focus-visible {
    outline-offset: -2px;
  }
</style>
