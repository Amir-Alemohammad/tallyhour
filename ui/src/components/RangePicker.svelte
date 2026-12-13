<script lang="ts">
  import { PRESET_LABELS, RANGE_TEXT, REPORTS_TEXT } from "../constants/reports";
  import { CalendarMonth } from "../services/CalendarMonth";
  import { DateText } from "../services/DateText";
  import { RangeDraft } from "../services/RangeDraft";
  import type { PeriodInput } from "../types/generated/PeriodInput";
  import type { PresetView } from "../types/generated/PresetView";
  import type { PresetChoice } from "../types/reports";
  import Button from "./Button.svelte";
  import Icon from "./Icon.svelte";
  import MonthGrid from "./MonthGrid.svelte";
  import Popover from "./Popover.svelte";

  let {
    label,
    period,
    preset,
    presets,
    onapply,
  }: {
    label: string;
    period: PeriodInput | null;
    preset: PresetChoice;
    presets: PresetView[];
    onapply: (period: PeriodInput, preset: PresetChoice) => void;
  } = $props();

  let open = $state(false);
  let draft = $state<RangeDraft | null>(null);

  function toggle() {
    if (open) {
      open = false;
      return;
    }
    const today = DateText.iso(new Date());
    draft = RangeDraft.open(period ?? { start: today, end: today }, preset);
    open = true;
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
            {PRESET_LABELS.custom}
          </button>
        </div>
        <div class="body">
          <div class="fields">
            <label for="range-from" class="lbl">{RANGE_TEXT.from}</label>
            <input id="range-from" class="mono" value={current.fromLabel} readonly />
            <label for="range-to" class="lbl">{RANGE_TEXT.to}</label>
            <input id="range-to" class="mono" value={current.toLabel} readonly />
            <span class="steps">
              <button
                type="button"
                class="btn"
                aria-label={RANGE_TEXT.previousMonth}
                onclick={() => (draft = current.step(-1))}
              >
                <Icon name="prev" size={14} />
              </button>
              <button
                type="button"
                class="btn"
                aria-label={RANGE_TEXT.nextMonth}
                onclick={() => (draft = current.step(1))}
              >
                <Icon name="next" size={14} />
              </button>
            </span>
          </div>
          <div class="months">
            {#each [current.view, current.view + 1] as index (index)}
              {@const year = CalendarMonth.yearOf(index)}
              {@const month0 = CalendarMonth.monthOf(index)}
              <div class="month">
                <div class="title">{CalendarMonth.title(year, month0)}</div>
                <MonthGrid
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
  .cal {
    color: var(--muted);
    display: inline-flex;
  }
  .text {
    font-weight: 600;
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
  .steps .btn {
    padding: 0 12px;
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
