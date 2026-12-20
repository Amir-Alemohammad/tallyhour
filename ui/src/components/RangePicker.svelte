<script lang="ts">
  import { untrack } from "svelte";
  import { RANGE_TEXT, REPORTS_TEXT } from "../constants/reports";
  import { AppClock } from "../services/AppClock";
  import { CalendarMonth } from "../services/CalendarMonth";
  import { DateText } from "../services/DateText";
  import { RangeDraft } from "../services/RangeDraft";
  import type { PeriodInput } from "../types/generated/PeriodInput";
  import type { PresetView } from "../types/generated/PresetView";
  import type { PresetChoice } from "../types/reports";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import IconButton from "./IconButton.svelte";
  import MonthGrid from "./MonthGrid.svelte";
  import Popover from "./Popover.svelte";

  let {
    label,
    period,
    preset,
    presets,
    onapply,
    open = $bindable(false),
  }: {
    label: string;
    period: PeriodInput | null;
    preset: PresetChoice;
    presets: PresetView[];
    onapply: (period: PeriodInput, preset: PresetChoice) => void;
    open?: boolean;
  } = $props();

  let draft = $state<RangeDraft | null>(null);

  /** A fresh draft starts whenever the picker opens, from the button or from outside. */
  $effect(() => {
    if (!open) {
      draft = null;
      return;
    }
    untrack(() => {
      const today = DateText.iso(AppClock.current().today());
      draft = RangeDraft.open(period ?? { start: today, end: today }, preset);
    });
  });

  function toggle() {
    open = !open;
  }

  function apply() {
    if (draft === null) return;
    const result = draft.result();
    open = false;
    onapply(result.period, result.preset);
  }
</script>

<div class="pk">
  <button
    type="button"
    class="btn"
    class:open
    aria-haspopup="dialog"
    aria-expanded={open}
    onclick={toggle}
  >
    <span class="cal"><Icon name="calendar" size={16} /></span>
    <span class="text">{label}</span>
  </button>
  <Popover
    {open}
    onclose={() => (open = false)}
    ariaLabel={REPORTS_TEXT.pickPeriod}
    width="640px"
    align="end"
  >
    {#if draft}
      {@const current = draft}
      <div class="layout">
        <div class="presets">
          {#each presets as item (item.kind)}
            <button
              type="button"
              class="ps"
              class:on={current.preset === item.kind}
              aria-pressed={current.preset === item.kind}
              onclick={() => (draft = current.choosePreset(item))}
            >
              {item.label}
            </button>
          {/each}
          <button
            type="button"
            class="ps"
            class:on={current.preset === "custom"}
            aria-pressed={current.preset === "custom"}
            onclick={() => (draft = current.chooseCustom())}
          >
            {RANGE_TEXT.customRange}
          </button>
        </div>
        <div class="body">
          <div class="fields">
            <label for="range-from" class="lbl">{RANGE_TEXT.from}</label>
            <input id="range-from" class="mono" value={current.fromLabel} readonly />
            <label for="range-to" class="lbl">{RANGE_TEXT.to}</label>
            <input id="range-to" class="mono" value={current.toLabel} readonly />
            <span class="steps">
              <IconButton
                label={RANGE_TEXT.previousMonth}
                icon="prev"
                size="sm"
                onclick={() => (draft = current.step(-1))}
              />
              <IconButton
                label={RANGE_TEXT.nextMonth}
                icon="next"
                size="sm"
                onclick={() => (draft = current.step(1))}
              />
            </span>
          </div>
          <div class="months">
            {#each [current.view, current.view + 1] as index (index)}
              {@const year = CalendarMonth.yearOf(index)}
              {@const month0 = CalendarMonth.monthOf(index)}
              <div class="month">
                <div class="title">{CalendarMonth.title(year, month0)}</div>
                <MonthGrid
                  range
                  {year}
                  {month0}
                  mark={(iso) => current.mark(iso)}
                  onpick={(date) => (draft = current.pickDay(DateText.iso(date)))}
                />
              </div>
            {/each}
          </div>
          <div class="foot">
            <span class="lbl">{current.hint}</span>
            <span class="actions">
              <Button onclick={() => (open = false)}>{RANGE_TEXT.cancel}</Button>
              <Button variant="primary" onclick={apply}>{RANGE_TEXT.apply}</Button>
            </span>
          </div>
        </div>
      </div>
    {/if}
  </Popover>
</div>

<style>
  .btn.open {
    border-color: var(--accent);
  }
  .pk > .btn {
    padding: 0 14px;
  }
  .cal {
    display: inline-flex;
  }
  .text {
    white-space: nowrap;
  }
  .layout {
    display: flex;
    flex-wrap: wrap;
    overflow: hidden;
  }
  .presets {
    flex: 1 0 150px;
    padding: 4px;
    border-right: 1px solid var(--line);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .ps {
    padding: 8px 10px;
    border-radius: 7px;
    font-size: 13px;
    min-height: 36px;
    font-weight: 600;
    text-align: left;
    background: transparent;
    color: var(--text);
  }
  .ps:not(.on):hover {
    background: var(--raise);
  }
  .ps.on {
    background: var(--soft);
    color: var(--accent);
  }
  .body {
    flex: 999 1 420px;
    padding: 10px 12px;
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .fields {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
    align-items: center;
  }
  .fields input {
    width: 128px;
  }
  .steps {
    margin-left: auto;
    display: flex;
    gap: 4px;
  }
  .months {
    display: flex;
    gap: 20px;
    flex-wrap: wrap;
  }
  .month {
    flex: 1 1 200px;
  }
  .title {
    font-weight: 600;
    font-size: 13px;
    margin-bottom: 6px;
    text-align: center;
  }
  .foot {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 10px;
    border-top: 1px solid var(--line);
    padding-top: 12px;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
</style>
