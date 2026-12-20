<script lang="ts">
  import { WEEK_RANGE_SEPARATOR } from "../../constants/export";
  import type { PreviewChart } from "../../types/generated/PreviewChart";

  let { chart }: { chart: PreviewChart } = $props();
</script>

<div class="chart">
  <div class="bars">
    {#each chart.bars as bar, index (index)}
      <div class="slot">
        <div class="week-bar" style:height="{bar.percent}%">
          <span class="value">
            {#each bar.value.split(" ") as part, partIndex (partIndex)}
              <span class="part">{part}</span>
            {/each}
          </span>
        </div>
      </div>
    {/each}
  </div>
  <div class="labels">
    {#each chart.bars as bar, index (index)}
      <!-- Split at the dash so the label may wrap after it, as the PDF's does. -->
      <span class="week">
        {#each bar.label.split(WEEK_RANGE_SEPARATOR) as part, partIndex (partIndex)}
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
    padding-top: 26px;
    border-bottom: 1px solid #eef0f2;
  }
  .slot {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: flex-end;
    align-items: center;
    /* Lets the value size itself to the slot: it wraps at its space only when it would overflow. */
    container-type: inline-size;
  }
  /* Not `.bar`: the global progress-bar rule in controls.css would clip the value label. */
  .week-bar {
    position: relative;
    width: 60%;
    max-width: 28px;
    background: #7d93e8;
  }
  .value {
    position: absolute;
    bottom: 100%;
    left: 50%;
    transform: translateX(-50%);
    width: 100cqw;
    padding-bottom: 2px;
    text-align: center;
    font-size: 8px;
    color: #4d565c;
  }
  /* The space between hours and minutes: the one place the value may wrap. */
  .part + .part::before {
    content: " ";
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
