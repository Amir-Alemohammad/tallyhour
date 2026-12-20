<script lang="ts">
  import { WEEK_RANGE_SEPARATOR } from "../../constants/export";
  import type { PreviewChart } from "../../types/generated/PreviewChart";

  let { chart }: { chart: PreviewChart } = $props();

  /** A week label in two parts so it may wrap after the dash, as the PDF's does. */
  const parts = (label: string): string[] => label.split(WEEK_RANGE_SEPARATOR);
</script>

<div class="chart">
  <div class="bars">
    {#each chart.bars as bar, index (index)}
      <div class="slot">
        <div class="bar" style:height="{bar.percent}%">
          <span class="value">{bar.value}</span>
        </div>
      </div>
    {/each}
  </div>
  <div class="labels">
    {#each chart.bars as bar, index (index)}
      <span class="week">
        {#each parts(bar.label) as part, partIndex (partIndex)}
          {#if partIndex > 0}{WEEK_RANGE_SEPARATOR}<wbr />{/if}{part}
        {/each}
      </span>
    {/each}
  </div>
  <div class="total">
    <span>{chart.total_label}</span>
    <span>{chart.total}</span>
  </div>
</div>

<style>
  .chart {
    padding: 0 6px;
  }
  .bars {
    display: flex;
    height: 110px;
    box-sizing: border-box;
    padding-top: 12px;
    border-bottom: 1px solid #eef0f2;
  }
  .slot {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    align-items: center;
  }
  .bar {
    position: relative;
    width: 60%;
    max-width: 28px;
    background: #7d93e8;
    border-radius: 2px 2px 0 0;
  }
  .value {
    position: absolute;
    bottom: 100%;
    left: 50%;
    transform: translateX(-50%);
    padding-bottom: 2px;
    font-size: 8px;
    color: #4d565c;
    white-space: nowrap;
  }
  .labels {
    display: flex;
    padding-top: 3px;
  }
  .week {
    flex: 1;
    min-width: 0;
    text-align: center;
    font-size: 8px;
    color: #4d565c;
  }
  .total {
    display: flex;
    justify-content: space-between;
    margin-top: 8px;
    padding-top: 6px;
    border-top: 1px solid #eef0f2;
    font-weight: 700;
  }
</style>
