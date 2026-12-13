<script lang="ts">
  import { onMount } from "svelte";
  import { REPORTS_TEXT } from "../../constants/reports";
  import { ReportsCopy } from "../../services/ReportsCopy";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { MonthOverrideStore } from "../../stores/MonthOverrideStore";
  import type { ReportPeriodStore } from "../../stores/ReportPeriodStore";
  import type { ReportsStore } from "../../stores/ReportsStore";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import EntryEditor from "../tracker/EntryEditor.svelte";
  import DetailTab from "./DetailTab.svelte";
  import KpiTiles from "./KpiTiles.svelte";
  import ReportFilters from "./ReportFilters.svelte";
  import ReportsHeader from "./ReportsHeader.svelte";
  import SummaryTab from "./SummaryTab.svelte";
  import WeeklyTab from "./WeeklyTab.svelte";

  let {
    reports,
    period,
    overrides,
    tracker,
    catalog,
    onexport,
  }: {
    reports: ReportsStore;
    period: ReportPeriodStore;
    overrides: MonthOverrideStore;
    tracker: TrackerStore;
    catalog: CatalogStore;
    onexport: () => void;
  } = $props();

  const view = $derived(reports.view);
  const tab = $derived(reports.tab);
  const filter = $derived(reports.filter);
  const groupBy = $derived(reports.groupBy);
  const filtersActive = $derived(reports.filtersActive);
  const current = $derived(period.period);
  const preset = $derived(period.preset);
  const presets = $derived(period.presets);

  onMount(() => {
    void reports.load();
  });
</script>

<ReportsHeader
  tab={$tab}
  ontab={(next) => reports.setTab(next)}
  label={$view?.period.label ?? ""}
  period={$current}
  preset={$preset}
  presets={$presets}
  onshift={(direction) => void reports.shift(direction)}
  onapply={(next, choice) => void reports.applyPeriod(next, choice)}
  {onexport}
/>
{#if $view}
  <ReportFilters
    options={$view.options}
    filter={$filter}
    groupBy={$groupBy}
    active={$filtersActive}
    onfilter={(patch) => void reports.setFilter(patch)}
    ongroup={(by) => void reports.setGroupBy(by)}
    onclear={() => void reports.clearFilters()}
  />
  <KpiTiles kpis={$view.kpis} {overrides} />
  {#if $view.empty}
    <div class="card empty">{REPORTS_TEXT.empty}</div>
  {/if}
  {#if $tab === "summary"}
    <SummaryTab view={$view} groupBy={$groupBy} />
  {:else if $tab === "detailed"}
    <DetailTab
      detail={$view.detail}
      worked={$view.total_hours}
      onedit={(entry) => tracker.openEdit(entry)}
      ondelete={(entry) => void tracker.deleteEntry(entry)}
      onmore={() => void reports.showMore()}
    />
  {:else}
    <WeeklyTab weekly={$view.weekly} column={ReportsCopy.groupColumn($groupBy)} />
  {/if}
{/if}
<EntryEditor {tracker} {catalog} />

<style>
  .empty {
    padding: 36px;
    text-align: center;
    color: var(--muted);
  }
</style>
