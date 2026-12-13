<script lang="ts">
  import { onMount } from "svelte";
  import { get } from "svelte/store";
  import Card from "../../components/Card.svelte";
  import { CALENDAR_TEXT } from "../../constants/calendar";
  import { EntryForm } from "../../services/EntryForm";
  import type { CalendarStore } from "../../stores/CalendarStore";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { Ticker } from "../../stores/Ticker";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import type { CalendarBlockView } from "../../types/generated/CalendarBlockView";
  import type { CalendarDayView } from "../../types/generated/CalendarDayView";
  import type { HourSlotView } from "../../types/generated/HourSlotView";
  import EntryEditor from "../tracker/EntryEditor.svelte";
  import CalendarHeader from "./CalendarHeader.svelte";
  import DayColumn from "./DayColumn.svelte";
  import HourGutter from "./HourGutter.svelte";

  let {
    calendar,
    tracker,
    catalog,
    ticker,
    onopentracker,
  }: {
    calendar: CalendarStore;
    tracker: TrackerStore;
    catalog: CatalogStore;
    ticker: Ticker;
    onopentracker: () => void;
  } = $props();

  const view = $derived(calendar.view);
  const now = $derived(ticker.now);

  onMount(() => void calendar.load());

  function add(day: CalendarDayView, slot: HourSlotView): void {
    const form = EntryForm.forSlot(day.date, slot, get(tracker.draft), get(catalog.projects));
    tracker.openAdd(form);
  }

  function open(block: CalendarBlockView): void {
    if (block.live) onopentracker();
    else tracker.openEdit(block.entry);
  }
</script>

<div class="screen">
  <CalendarHeader
    label={$view?.label ?? ""}
    onshift={(direction) => void calendar.shift(direction)}
    onthisweek={() => void calendar.thisWeek()}
  />
  <p class="hint">{CALENDAR_TEXT.hint}</p>
  {#if $view}
    {@const week = $view}
    <Card padding="12px 12px 16px">
      <div class="scroll">
        <div class="grid">
          <HourGutter hours={week.hours} />
          {#each week.days as day (day.date)}
            <DayColumn
              {day}
              hours={week.hours}
              windowMinutes={week.window_minutes}
              asOfMs={week.as_of_utc_ms}
              nowMs={$now}
              onadd={add}
              onopen={open}
            />
          {/each}
        </div>
      </div>
    </Card>
  {/if}
  <EntryEditor {tracker} {catalog} />
</div>

<style>
  .screen {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .hint {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
  }
  .scroll {
    overflow-x: auto;
  }
  .grid {
    display: flex;
    min-width: 780px;
  }
</style>
