<script lang="ts">
  import IconButton from "../../components/IconButton.svelte";
  import type { EntryView } from "../../types/generated/EntryView";

  let {
    entry,
    oncontinue,
    onedit,
    ondelete,
  }: {
    entry: EntryView;
    oncontinue: () => void;
    onedit: () => void;
    ondelete: () => void;
  } = $props();
</script>

<div class="row">
  <button
    type="button"
    class="desc"
    style:color={entry.description ? "var(--text)" : "var(--muted)"}
    onclick={onedit}
  >
    {entry.description || "(no description)"}
  </button>
  <span class="proj">
    <span class="dot" style:background={entry.project_color}></span>
    <span class="pname" style:color={entry.project_color}>{entry.project_name}</span>
  </span>
  <span class="tags">{entry.tag_names.join(", ")}</span>
  <span
    class="bill"
    style:color={entry.billable ? "var(--accent)" : "var(--muted)"}
    aria-label={entry.billable ? "Billable" : "Not billable"}
  >
    $
  </span>
  <button type="button" class="range" onclick={onedit}>{entry.range_label}</button>
  <span class="mono dur">{entry.duration_label}</span>
  <span class="actions">
    <IconButton label="Continue this entry" icon="play" onclick={oncontinue} />
    <IconButton label="Edit entry" icon="edit" onclick={onedit} />
    <IconButton label="Delete entry" tone="destructive" icon="trash" onclick={ondelete} />
  </span>
</div>

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px;
    padding: 6px 10px 6px 16px;
    border-top: 1px solid var(--line);
  }
  .row:hover {
    background: var(--raise);
  }
  .row {
    transition: background-color 0.12s;
  }
  .range:hover {
    color: var(--text);
  }
  .desc {
    flex: 1 1 200px;
    font-weight: 500;
    padding: 6px 0;
    text-align: left;
  }
  .proj {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    width: 170px;
    min-width: 0;
  }
  .pname {
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .tags {
    font-size: 12px;
    color: var(--muted);
    width: 90px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .bill {
    font-weight: 700;
  }
  .range {
    color: var(--muted);
    font-size: 13px;
    width: 112px;
    padding: 6px 0;
  }
  .dur {
    font-weight: 600;
    width: 52px;
    text-align: right;
  }
  .actions {
    display: flex;
  }
</style>
