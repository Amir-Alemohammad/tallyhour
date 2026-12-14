<script lang="ts">
  import { AppClock } from "../services/AppClock";
  import { CalendarMonth } from "../services/CalendarMonth";
  import type { CellMark } from "../types/calendar";
  import { DateText } from "../services/DateText";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";
  import MonthGrid from "./MonthGrid.svelte";
  import Popover from "./Popover.svelte";

  let {
    value,
    onpick,
    ariaLabel,
  }: {
    value: string;
    onpick: (iso: string) => void;
    ariaLabel: string;
  } = $props();

  let open = $state(false);
  /** Month in view, as a `CalendarMonth.monthIndex`. */
  let view = $state(0);

  const selected = $derived(DateText.parse(value));
  const year = $derived(CalendarMonth.yearOf(view));
  const month0 = $derived(CalendarMonth.monthOf(view));
  const label = $derived(
    selected ? DateText.dayLabel(selected, AppClock.current().today()) : "Pick a date",
  );

  function toggle() {
    if (!open) {
      const anchor = selected ?? AppClock.current().today();
      view = CalendarMonth.monthIndex(anchor);
    }
    open = !open;
  }

  function mark(iso: string): CellMark {
    return iso === value ? "selected" : "none";
  }

  function choose(date: Date) {
    open = false;
    onpick(DateText.iso(date));
  }
</script>

<div class="pk">
  <button
    type="button"
    class="btn"
    class:open
    aria-haspopup="dialog"
    aria-expanded={open}
    aria-label={ariaLabel}
    onclick={toggle}
  >
    <span class="cal"><Icon name="calendar" size={16} /></span>
    <span class="text">{label}</span>
    <span class="chev" class:up={open}><Icon name="chevron" size={14} /></span>
  </button>
  <Popover {open} onclose={() => (open = false)} ariaLabel="Choose a date" width="288px">
    <div class="head">
      <IconButton label="Previous month" icon="prev" size="sm" onclick={() => (view -= 1)} />
      <span class="title">{CalendarMonth.title(year, month0)}</span>
      <IconButton label="Next month" icon="next" size="sm" onclick={() => (view += 1)} />
    </div>
    <MonthGrid {year} {month0} {mark} onpick={choose} />
    <div class="foot">
      <button type="button" class="btn small" onclick={() => choose(AppClock.current().today())}>
        Today
      </button>
      <button
        type="button"
        class="btn small"
        onclick={() => choose(DateText.addDays(AppClock.current().today(), -1))}
      >
        Yesterday
      </button>
    </div>
  </Popover>
</div>

<style>
  .btn {
    justify-content: flex-start;
  }
  .btn.open {
    border-color: var(--accent);
  }
  .cal {
    color: var(--muted);
    display: inline-flex;
  }
  .text {
    font-weight: 600;
    flex: 1;
    text-align: left;
    white-space: nowrap;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }
  .title {
    font-weight: 600;
    font-size: 14px;
  }
  .foot {
    display: flex;
    gap: 6px;
    margin-top: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--line);
  }
  .small {
    min-height: 32px;
    font-size: 13px;
    padding: 0 10px;
  }
</style>
