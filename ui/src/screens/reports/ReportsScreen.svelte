<script lang="ts">
  import { onMount } from "svelte";
  import { REPORTS_TEXT } from "../../constants/reports";
  import { ReportsCopy } from "../../services/ReportsCopy";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { MonthOverrideStore } from "../../stores/MonthOverrideStore";
  import type { ExportStore } from "../../stores/ExportStore";
  import type { ReportPeriodStore } from "../../stores/ReportPeriodStore";
  import type { ReportsStore } from "../../stores/ReportsStore";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import EntryEditor from "../tracker/EntryEditor.svelte";
  import DetailTab from "./DetailTab.svelte";
  import ExportDialog from "./ExportDialog.svelte";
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
    exporter,
  }: {
    reports: ReportsStore;
    period: ReportPeriodStore;
    overrides: MonthOverrideStore;
    tracker: TrackerStore;
    catalog: CatalogStore;
    exporter: ExportStore;
  } = $props();

  const view = $derived(reports.view);
  const tab = $derived(reports.tab);
  const filter = $derived(reports.filter);
  const groupBy = $derived(reports.groupBy);
  const filtersActive = $derived(reports.filtersActive);
  const current = $derived(period.period);
  const preset = $derived(period.preset);
  const presets = $derived(period.presets);

  let rangeOpen = $state(false);
  let resumeExport = $state(false);

  /** The period picker is closed, by Apply or Cancel: back to the export dialog. */
  $effect(() => {
    if (rangeOpen || !resumeExport) return;
    resumeExport = false;
    void exporter.show();
  });

  function changeExportPeriod() {
    exporter.hide();
    resumeExport = true;
    rangeOpen = true;
  }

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
  onexport={() => void exporter.show()}
  bind:rangeOpen
/>
<ExportDialog
  store={exporter}
  periodLabel={$view?.period.label ?? ""}
  groupBy={$groupBy}
  onchangeperiod={changeExportPeriod}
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
