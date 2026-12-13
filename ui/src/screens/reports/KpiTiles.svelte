<script lang="ts">
  import Kpi from "../../components/Kpi.svelte";
  import ProgressBar from "../../components/ProgressBar.svelte";
  import { PERCENT_SCALE, REPORTS_TEXT } from "../../constants/reports";
  import { KpiParts } from "../../services/KpiParts";
  import type { MonthOverrideStore } from "../../stores/MonthOverrideStore";
  import type { ReportKpis } from "../../types/generated/ReportKpis";
  import RequiredTile from "./RequiredTile.svelte";

  let { kpis, overrides }: { kpis: ReportKpis; overrides: MonthOverrideStore } = $props();
</script>

<div class="tiles">
  <div class="card">
    <Kpi label={REPORTS_TEXT.kpiWorked} parts={KpiParts.duration(kpis.worked)}>
      <ProgressBar value={kpis.progress_percent / PERCENT_SCALE} tone={kpis.met ? "ok" : "warn"} />
      <div class="note">{kpis.worked_note}</div>
    </Kpi>
  </div>
  <div class="card">
    <RequiredTile kpi={kpis.required} note={kpis.required_note} {overrides} />
  </div>
  <div class="card">
    <Kpi
      label={kpis.difference_label}
      parts={KpiParts.duration(kpis.difference)}
      tone={kpis.difference_tone}
    >
      <div class="note">{kpis.difference_note}</div>
    </Kpi>
  </div>
  <div class="card salary">
    <Kpi label={REPORTS_TEXT.kpiSalary} parts={KpiParts.money(kpis.salary)} tone="ok" money>
      <div class="note">{kpis.salary_note}</div>
    </Kpi>
  </div>
</div>

<style>
  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
    gap: 14px;
  }
  .card {
    padding: 16px;
  }
  .salary {
    background: var(--okSoft);
    border-color: transparent;
  }
  .note {
    font-size: 12px;
    color: var(--muted);
    margin-top: 6px;
  }
</style>
