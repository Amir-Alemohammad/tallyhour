<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Icon from "../../components/Icon.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import RangePicker from "../../components/RangePicker.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import { REPORT_TAB_OPTIONS, REPORTS_TEXT } from "../../constants/reports";
  import type { PeriodInput } from "../../types/generated/PeriodInput";
  import type { PresetView } from "../../types/generated/PresetView";
  import type { PresetChoice, ReportTab, ShiftDirection } from "../../types/reports";

  let {
    tab,
    ontab,
    label,
    period,
    preset,
    presets,
    onshift,
    onapply,
    onexport,
  }: {
    tab: ReportTab;
    ontab: (tab: ReportTab) => void;
    label: string;
    period: PeriodInput | null;
    preset: PresetChoice;
    presets: PresetView[];
    onshift: (direction: ShiftDirection) => void;
    onapply: (period: PeriodInput, preset: PresetChoice) => void;
    onexport: () => void;
  } = $props();
</script>

<div class="bar">
  <div class="left">
    <h1 class="h">{REPORTS_TEXT.title}</h1>
    <Segmented
      options={REPORT_TAB_OPTIONS}
      value={tab}
      onchange={ontab}
      ariaLabel={REPORTS_TEXT.tabsAria}
    />
  </div>
  <div class="right">
    <IconButton label={REPORTS_TEXT.previousPeriod} icon="prev" onclick={() => onshift(-1)} />
    <RangePicker {label} {period} {preset} {presets} {onapply} />
    <IconButton label={REPORTS_TEXT.nextPeriod} icon="next" onclick={() => onshift(1)} />
    <Button variant="primary" onclick={onexport}>
      <Icon name="download" size={16} />{REPORTS_TEXT.export}
    </Button>
  </div>
</div>

<style>
  .bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .left {
    display: flex;
    align-items: center;
    gap: 20px;
    flex-wrap: wrap;
  }
  .h {
    font-size: 24px;
  }
  .right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
