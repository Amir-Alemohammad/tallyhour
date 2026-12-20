<script lang="ts">
  import type { PagePreview as PagePreviewModel } from "../../types/generated/PagePreview";
  import WeekChart from "./WeekChart.svelte";

  let { page }: { page: PagePreviewModel } = $props();
</script>

<!-- A paper page: fixed colors, not theme variables. -->
<article class="page">
  <div class="top">
    <div>
      <div class="title">{page.title}</div>
      <div class="period">{page.period_label}</div>
      {#if page.filters}<div class="period">{page.filters}</div>{/if}
    </div>
    <div class="who">
      {#if page.employee}<div>{page.employee}</div>{/if}
      {#if page.manager_line}<div>{page.manager_line}</div>{/if}
    </div>
  </div>
  {#each page.tables as table, index (index)}
    <div class="block">
      {#if table.title}<div class="caption">{table.title}</div>{/if}
      {#if table.chart}
        <WeekChart chart={table.chart} />
      {:else}
        <table class="pt" class:headless={!table.header}>
          <colgroup>
            {#each table.columns as column, columnIndex (columnIndex)}
              <col style:width="{column.width}%" />
            {/each}
          </colgroup>
          {#if table.header}
            <thead>
              <tr>
                {#each table.columns as column, columnIndex (columnIndex)}
                  <th scope="col" class:right={column.right}>
                    {column.header}
                  </th>
                {/each}
              </tr>
            </thead>
          {/if}
          <tbody>
            {#each table.rows as row, rowIndex (rowIndex)}
              <tr class:strong={row.strong} class:due={row.due}>
                {#each row.cells as cell, cellIndex (cellIndex)}
                  <td
                    class:right={table.columns[cellIndex]?.right}
                    class:extra={row.tones[cellIndex] === "extra"}
                    class:missing={row.tones[cellIndex] === "missing"}
                  >
                    {cell}
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
      {#if table.note}<div class="note">{table.note}</div>{/if}
    </div>
  {/each}
  {#if page.signature.length > 0}
    <div class="signature">
      {#each page.signature as label (label)}
        <div class="sign">{label}</div>
      {/each}
    </div>
  {/if}
  <div class="footer">{page.footer}</div>
</article>

<style>
  .page {
    width: 100%;
    max-width: 440px;
    box-sizing: border-box;
    background: #ffffff;
    color: #1b1f22;
    border-radius: 4px;
    padding: 26px 26px 22px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
    font-size: 10px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    align-self: flex-start;
  }
  .top {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
    gap: 12px;
  }
  .title {
    font-family: var(--fontHead);
    font-size: 18px;
    font-weight: 700;
  }
  .period {
    color: #4d565c;
    margin-top: 2px;
  }
  .who {
    text-align: right;
    color: #4d565c;
  }
  .caption,
  .pt th {
    font-size: 8px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: #4d565c;
  }
  .caption {
    padding-left: 6px;
    margin-bottom: 4px;
  }
  .pt {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
    overflow: clip;
    font-size: 10px;
    color: #1b1f22;
  }
  .pt th,
  .pt td {
    box-sizing: border-box;
    height: 18px;
    padding: 0 6px;
    border-bottom: 1px solid #eef0f2;
    text-align: left;
  }
  .pt tbody tr:last-child td {
    border-bottom: none;
  }
  .pt tbody tr:has(+ tr.due) td {
    border-bottom: none;
  }
  .pt .right {
    text-align: right;
  }
  .pt tr.strong td {
    font-weight: 700;
  }
  .pt tr.due td {
    height: 28px;
    border-top: 1.5px solid #1b1f22;
    font-weight: 700;
  }
  .pt tr.due td.right {
    font-size: 13px;
  }
  .pt td.extra {
    color: #9a5a00;
  }
  .pt td.missing {
    color: #c2373a;
  }
  .note {
    color: #6b747a;
    margin-top: 4px;
  }
  .signature {
    display: flex;
    gap: 20px;
    margin-top: 24px;
  }
  .sign {
    flex: 1;
    border-top: 1px solid #8a9298;
    padding-top: 4px;
    color: #4d565c;
  }
  .footer {
    color: #6b747a;
    font-size: 9px;
  }
</style>
