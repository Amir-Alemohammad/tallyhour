<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Card from "../../components/Card.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import ProgressBar from "../../components/ProgressBar.svelte";
  import { PROJECT_COLUMNS, PROJECTS_COPY } from "../../constants/projects";
  import type { ProjectRowView } from "../../types/generated/ProjectRowView";

  let {
    rows,
    onedit,
    onarchive,
    ondelete,
  }: {
    rows: ProjectRowView[];
    onedit: (row: ProjectRowView) => void;
    onarchive: (row: ProjectRowView) => void;
    ondelete: (row: ProjectRowView) => void;
  } = $props();
</script>

<div class="scroll">
  <Card>
    <table>
      <thead>
        <tr>
          {#each PROJECT_COLUMNS as column (column.label)}
            <th scope="col" style:width={column.width} style:text-align={column.align}>
              {column.label}
            </th>
          {/each}
        </tr>
      </thead>
      <tbody>
        {#each rows as row (row.id)}
          <tr>
            <th scope="row" style:color={row.archived ? "var(--muted)" : "var(--text)"}>
              <span class="dot" style:background={row.color}></span>{row.name}
              {#if row.archived}<span class="status">{PROJECTS_COPY.archivedTag}</span>{/if}
            </th>
            <td class="mono right">{row.month_label}</td>
            <td>
              {#if row.estimate_percent !== null}
                <ProgressBar value={row.estimate_percent / 100} color={row.color} />
                <div class="est">{row.estimate_label}</div>
              {:else}
                <span class="muted">{PROJECTS_COPY.noEstimate}</span>
              {/if}
            </td>
            <td>{row.billable_default ? PROJECTS_COPY.yes : PROJECTS_COPY.no}</td>
            <td class="right actions">
              <span class="buttons">
                <Button class="small" onclick={() => onedit(row)}>{PROJECTS_COPY.edit}</Button>
                <Button class="small" onclick={() => onarchive(row)}>
                  {row.archived ? PROJECTS_COPY.restore : PROJECTS_COPY.archive}
                </Button>
                <IconButton
                  label={PROJECTS_COPY.deleteProject}
                  icon="trash"
                  onclick={() => ondelete(row)}
                />
              </span>
            </td>
          </tr>
        {:else}
          <tr>
            <td colspan={PROJECT_COLUMNS.length} class="muted empty">{PROJECTS_COPY.noProjects}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </Card>
</div>

<style>
  .scroll :global(.card) {
    overflow-x: auto;
  }
  table {
    width: 100%;
    min-width: 760px;
    border-collapse: separate;
    border-spacing: 0;
    font-size: 13px;
  }
  th,
  td {
    padding: 10px 12px;
    border-bottom: 1px solid var(--line);
    text-align: left;
  }
  thead th {
    font-size: 11px;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--muted);
    font-weight: 600;
  }
  tbody tr:last-child th,
  tbody tr:last-child td {
    border-bottom: 0;
  }
  .right {
    text-align: right;
  }
  .dot {
    margin-right: 8px;
  }
  .status {
    font-size: 11px;
    color: var(--muted);
    font-weight: 500;
  }
  .muted {
    color: var(--muted);
  }
  .empty {
    text-align: center;
    padding: 24px 12px;
  }
  .est {
    font-size: 11px;
    color: var(--muted);
    margin-top: 4px;
  }
  td :global(.bar) {
    margin-top: 0;
  }
  .actions {
    padding: 4px 8px;
    white-space: nowrap;
  }
  .buttons {
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  .buttons :global(.small) {
    min-height: 34px;
    padding: 0 12px;
    font-size: 13px;
  }
</style>
