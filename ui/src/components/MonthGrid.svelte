<script lang="ts">
  import { AppClock } from "../services/AppClock";
  import { CalendarMonth } from "../services/CalendarMonth";
  import { DateText } from "../services/DateText";
  import { WEEKDAY_HEADERS } from "../constants/time";
  import type { CellMark } from "../types/calendar";

  let {
    year,
    month0,
    mark,
    onpick,
    range = false,
  }: {
    year: number;
    month0: number;
    mark: (iso: string) => CellMark;
    onpick: (date: Date) => void;
    /** The range picker's lighter cells: no weekend tint, today in accent without a ring. */
    range?: boolean;
  } = $props();

  const cells = $derived(CalendarMonth.cells(year, month0));
  const today = $derived(AppClock.current().today());
  const todayIso = $derived(DateText.iso(today));
</script>

<div class="grid" class:range>
  {#each WEEKDAY_HEADERS as header (header)}
    <span class="lbl hdr">{header}</span>
  {/each}
  {#each cells as cell, index (index)}
    {#if cell.date && cell.iso}
      {@const date = cell.date}
      {@const cellMark = mark(cell.iso)}
      <button
        type="button"
        class="mono dcell"
        class:sel={cellMark === "selected"}
        class:inside={cellMark === "inside"}
        class:today={cell.iso === todayIso && cellMark !== "selected"}
        class:weekend={cell.weekend}
        aria-label={DateText.dayLabel(date, today)}
        aria-pressed={cellMark === "selected"}
        onclick={() => onpick(date)}
      >
        {cell.day}
      </button>
    {:else}
      <button type="button" class="mono dcell" disabled aria-hidden="true"></button>
    {/if}
  {/each}
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(7, minmax(0, 1fr));
    gap: 2px;
  }
  .hdr {
    padding: 4px 0;
    font-size: 11px;
    text-align: center;
  }
  .dcell {
    height: 34px;
    text-align: center;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 500;
    background: transparent;
    color: var(--text);
  }
  .dcell:not(:disabled):hover {
    outline: 1px solid var(--line);
  }
  .dcell.weekend {
    color: var(--muted);
  }
  .dcell.today {
    color: var(--accent);
    font-weight: 700;
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  .range .dcell {
    height: 32px;
    border-radius: 6px;
    font-weight: 400;
  }
  .range .dcell.weekend {
    color: var(--text);
  }
  .range .dcell.today {
    color: var(--accent);
    font-weight: 700;
    box-shadow: none;
  }
  .range .dcell.sel {
    color: var(--accentInk);
    font-weight: 700;
  }
  .dcell.inside {
    background: var(--soft);
  }
  .dcell.sel {
    background: var(--accent);
    color: var(--accentInk);
    font-weight: 700;
  }
</style>
