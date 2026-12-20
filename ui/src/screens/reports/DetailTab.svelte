<script lang="ts">
  import Button from "../../components/Button.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import { DETAIL_TABLE_COLUMNS, REPORTS_TEXT } from "../../constants/reports";
  import type { DetailPage } from "../../types/generated/DetailPage";
  import type { EntryView } from "../../types/generated/EntryView";

  let {
    detail,
    worked,
    onedit,
    ondelete,
    onmore,
  }: {
    detail: DetailPage;
    worked: string;
    onedit: (entry: EntryView) => void;
    ondelete: (entry: EntryView) => void;
    onmore: () => void;
  } = $props();
</script>

<div class="card scroll">
  <table class="t rows-hover">
    <thead>
      <tr>
        {#each DETAIL_TABLE_COLUMNS as col (col.label)}
          <th scope="col" style:width={col.width} style:text-align={col.align}>{col.label}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each detail.rows as row (row.entry.id)}
        <tr>
          <td class="mono">{row.date}</td>
          <td class:muted={row.description_muted}>{row.description}</td>
          <td>
            <span class="dot" style:background={row.entry.project_color}></span>{row.entry
              .project_name}
          </td>
          <td class="muted">{row.tags}</td>
          <td class="mono">{row.entry.range_label}</td>
          <td class="mono right">{row.duration}</td>
          <td class="right actions">
            <IconButton
              label={REPORTS_TEXT.editEntry}
              icon="edit"
              onclick={() => onedit(row.entry)}
            />
            <IconButton
              label={REPORTS_TEXT.deleteEntry}
              tone="destructive"
              icon="trash"
              onclick={() => ondelete(row.entry)}
            />
          </td>
        </tr>
      {/each}
    </tbody>
    <tfoot>
      <tr>
        <td>{detail.count_label}</td>
        <td></td>
        <td></td>
        <td></td>
        <td>{REPORTS_TEXT.total}</td>
        <td class="mono right">{worked}</td>
        <td></td>
      </tr>
    </tfoot>
  </table>
</div>
{#if detail.has_more}
  <div class="more">
    <Button onclick={onmore}>{REPORTS_TEXT.showMore}</Button>
  </div>
{/if}

<style>
  .scroll {
    overflow-x: auto;
  }
  table {
    min-width: 820px;
  }
  .dot {
    margin-right: 8px;
  }
  .actions {
    padding: 4px 8px;
    white-space: nowrap;
  }
  .more {
    display: flex;
    justify-content: center;
  }
</style>
