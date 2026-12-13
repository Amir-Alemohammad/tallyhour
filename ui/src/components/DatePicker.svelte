<script lang="ts">
  import { CalendarMonth } from "../services/CalendarMonth";
  import { WEEKDAY_HEADERS } from "../constants/time";
  import { DateText } from "../services/DateText";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";
  import Popover from "./Popover.svelte";

  const MONTHS_PER_YEAR = 12;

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
  /** Month in view as `year * 12 + month0`. */
  let view = $state(0);

  const selected = $derived(DateText.parse(value));
  const year = $derived(Math.floor(view / MONTHS_PER_YEAR));
  const month0 = $derived(view % MONTHS_PER_YEAR);
  const cells = $derived(open ? CalendarMonth.cells(year, month0) : []);
  const label = $derived(selected ? DateText.dayLabel(selected, new Date()) : "Pick a date");

  function toggle() {
    if (!open) {
      const anchor = selected ?? new Date();
      view = anchor.getFullYear() * MONTHS_PER_YEAR + anchor.getMonth();
    }
    open = !open;
  }

  function choose(date: Date) {
    open = false;
    onpick(DateText.iso(date));
  }

  function chooseIso(iso: string) {
    const date = DateText.parse(iso);
    if (date) choose(date);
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
    <div class="grid">
      {#each WEEKDAY_HEADERS as header (header)}
        <span class="lbl hdr">{header}</span>
      {/each}
      {#if open}
        {@const now = new Date()}
        {@const todayIso = DateText.iso(now)}
        {#each cells as cell, index (index)}
          {#if cell.iso}
            {@const isSelected = cell.iso === value}
            <button
              type="button"
              class="mono dcell"
              class:sel={isSelected}
              class:today={cell.iso === todayIso && !isSelected}
              class:weekend={cell.weekend}
              aria-label={DateText.dayLabel(DateText.parse(cell.iso) as Date, now)}
              aria-pressed={isSelected}
              onclick={() => chooseIso(cell.iso as string)}
            >
              {cell.day}
            </button>
          {:else}
            <button type="button" class="mono dcell" disabled aria-hidden="true"></button>
          {/if}
        {/each}
      {/if}
    </div>
    <div class="foot">
      <button type="button" class="btn small" onclick={() => choose(new Date())}>Today</button>
      <button
        type="button"
        class="btn small"
        onclick={() => choose(DateText.addDays(new Date(), -1))}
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
  .dcell.sel {
    background: var(--accent);
    color: var(--accentInk);
    font-weight: 700;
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
