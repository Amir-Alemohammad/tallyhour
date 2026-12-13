<script lang="ts">
  import { ReportsCopy } from "../../services/ReportsCopy";
  import type { ChartView } from "../../types/generated/ChartView";

  let { chart }: { chart: ChartView } = $props();

  const targetNote = $derived(ReportsCopy.targetNote(chart.target));
</script>

<div class="card chart">
  <div class="head">
    <span class="title">{chart.title}</span>
    <span class="lbl">{targetNote}</span>
  </div>
  <div class="plot" role="img" aria-label="{chart.title}, {targetNote}">
    <div class="target" style:bottom="{chart.target_percent}%"></div>
    {#each chart.bars as bar, index (index)}
      <div class="bar-col {bar.tone}" title={bar.tip} style:height="{bar.height_percent}%"></div>
    {/each}
  </div>
  <div class="ticks mono">
    {#each chart.ticks as tick, index (index)}<span>{tick}</span>{/each}
  </div>
</div>

<style>
  .chart {
    flex: 2 1 420px;
    padding: 16px 18px;
    min-width: 0;
  }
  .head {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    flex-wrap: wrap;
  }
  .title {
    font-weight: 600;
  }
  .plot {
    position: relative;
    height: 180px;
    margin-top: 16px;
    display: flex;
    align-items: flex-end;
    gap: 3px;
    border-bottom: 1px solid var(--line);
  }
  .target {
    position: absolute;
    left: 0;
    right: 0;
    border-top: 1px dashed var(--muted);
  }
  .bar-col {
    flex: 1;
    min-width: 2px;
    border-radius: 3px 3px 0 0;
  }
  .bar-col.ok {
    background: var(--ok);
  }
  .bar-col.warn {
    background: var(--warn);
  }
  .ticks {
    display: flex;
    justify-content: space-between;
    font-size: 11px;
    color: var(--muted);
    margin-top: 6px;
  }
</style>
