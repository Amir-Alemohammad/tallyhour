<script lang="ts">
  import { GROUP_BY_OPTIONS, REPORTS_COPY } from "../../constants/reports";
  import type { GroupBy } from "../../types/generated/GroupBy";
  import type { ReportView } from "../../types/generated/ReportView";
  import GroupTable from "./GroupTable.svelte";
  import HoursChart from "./HoursChart.svelte";
  import SplitList from "./SplitList.svelte";

  let { view, groupBy }: { view: ReportView; groupBy: GroupBy } = $props();

  const label = $derived(GROUP_BY_OPTIONS.find((option) => option.value === groupBy)?.label ?? "");
</script>

<div class="top">
  <HoursChart chart={view.chart} />
  <SplitList title={REPORTS_COPY.groupTitle(label)} groups={view.groups} />
</div>
<GroupTable
  column={label}
  groups={view.groups}
  totalHours={view.total_hours}
  totalValue={view.total_value}
/>
<p class="note">{REPORTS_COPY.valueNote(view.hourly_rate)}</p>

<style>
  .top {
    display: flex;
    flex-wrap: wrap;
    gap: 14px;
  }
  .note {
    margin: 0;
    font-size: 12px;
    color: var(--muted);
  }
</style>
