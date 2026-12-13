<script lang="ts">
  import { GROUP_COLUMN_WIDTH, GROUP_TABLE_COLUMNS, REPORTS_TEXT } from "../../constants/reports";
  import type { GroupView } from "../../types/generated/GroupView";

  let {
    column,
    groups,
    totalHours,
    totalValue,
  }: { column: string; groups: GroupView[]; totalHours: string; totalValue: string } = $props();
</script>

<div class="card scroll">
  <table class="t">
    <thead>
      <tr>
        <th scope="col" style:width={GROUP_COLUMN_WIDTH}>{column}</th>
        {#each GROUP_TABLE_COLUMNS as col (col.label)}
          <th scope="col" style:width={col.width} style:text-align={col.align}>{col.label}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each groups as group (group.key)}
        <tr>
          <th scope="row"><span class="dot" style:background={group.color}></span>{group.name}</th>
          <td class="muted">{group.sub}</td>
          <td class="mono right">{group.hours}</td>
          <td class="mono right">{group.share}</td>
          <td class="mono right">{group.value}</td>
        </tr>
      {/each}
    </tbody>
    <tfoot>
      <tr>
        <th scope="row">{REPORTS_TEXT.total}</th>
        <td></td>
        <td class="mono right">{totalHours}</td>
        <td class="mono right">100%</td>
        <td class="mono right">{totalValue}</td>
      </tr>
    </tfoot>
  </table>
</div>

<style>
  .scroll {
    overflow-x: auto;
  }
  table {
    min-width: 560px;
  }
  .right {
    text-align: right;
  }
  .muted {
    color: var(--muted);
  }
  .dot {
    margin-right: 8px;
  }
</style>
