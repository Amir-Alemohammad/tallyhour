<script lang="ts">
  import { REPORTS_TEXT, WEEKLY_GROUP_WIDTH, WEEKLY_TOTAL_WIDTH } from "../../constants/reports";
  import type { WeeklyView } from "../../types/generated/WeeklyView";

  let { weekly, column }: { weekly: WeeklyView; column: string } = $props();
</script>

<div class="card scroll">
  <table class="t">
    <thead>
      <tr>
        <th scope="col" style:width={WEEKLY_GROUP_WIDTH}>{column}</th>
        {#each weekly.columns as week, index (index)}
          <th scope="col" class="right">{week}</th>
        {/each}
        <th scope="col" class="right" style:width={WEEKLY_TOTAL_WIDTH}>{REPORTS_TEXT.total}</th>
      </tr>
    </thead>
    <tbody>
      {#each weekly.rows as row (row.key)}
        <tr>
          <th scope="row"><span class="dot" style:background={row.color}></span>{row.name}</th>
          {#each row.cells as cell, index (index)}
            <td class="mono right" class:muted={cell.empty}>{cell.text}</td>
          {/each}
          <td class="mono right row-total">{row.total}</td>
        </tr>
      {/each}
    </tbody>
    <tfoot>
      <tr>
        <th scope="row">{REPORTS_TEXT.total}</th>
        {#each weekly.totals as total, index (index)}
          <td class="mono right">{total}</td>
        {/each}
        <td class="mono right grand">{weekly.total}</td>
      </tr>
    </tfoot>
  </table>
</div>

<style>
  .scroll {
    overflow-x: auto;
  }
  table {
    min-width: 720px;
  }
  th,
  td {
    white-space: nowrap;
  }
  .dot {
    margin-right: 8px;
  }
  .row-total {
    font-weight: 600;
  }
  .grand {
    color: var(--accent);
  }
</style>
