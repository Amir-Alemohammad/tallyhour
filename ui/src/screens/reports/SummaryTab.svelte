<script lang="ts">
  import { ReportsCopy } from "../../services/ReportsCopy";
  import type { GroupBy } from "../../types/generated/GroupBy";
  import type { ReportView } from "../../types/generated/ReportView";
  import GroupTable from "./GroupTable.svelte";
  import HoursChart from "./HoursChart.svelte";
  import SplitList from "./SplitList.svelte";

  let { view, groupBy }: { view: ReportView; groupBy: GroupBy } = $props();
</script>

<div class="top">
  <HoursChart chart={view.chart} />
  <SplitList title={ReportsCopy.groupTitle(groupBy)} groups={view.groups} />
</div>
<GroupTable
  column={ReportsCopy.groupColumn(groupBy)}
  groups={view.groups}
  totalHours={view.total_hours}
  totalValue={view.total_value}
/>
<p class="note">{ReportsCopy.valueNote(view.hourly_rate)}</p>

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
