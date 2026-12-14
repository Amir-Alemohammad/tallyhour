<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import { DATA_TEXT, ORDER_OPTIONS } from "../../constants/data";
  import { DataCopy } from "../../services/DataCopy";
  import { ZoneCopy } from "../../services/ZoneCopy";
  import type { ImportStore } from "../../stores/ImportStore";
  import FigureList from "./FigureList.svelte";

  let { store }: { store: ImportStore } = $props();

  const preview = $derived(store.preview);
  const busy = $derived(store.busy);
</script>

<Dialog
  open={$preview !== null}
  title={DATA_TEXT.importTitle}
  maxWidth="560px"
  closeDisabled={$busy}
  onclose={() => void store.cancel()}
>
  {#if $preview}
    <span class="mono file">{$preview.file_name}</span>
    <span class="zone">{ZoneCopy.importLine($preview.zone_name)}</span>
    {#if $preview.date_order === null}
      <div class="ask">
        <span class="lbl">{DATA_TEXT.orderQuestion}</span>
        <span class="sample">{DataCopy.orderSample($preview.order_sample ?? "")}</span>
        <Segmented
          options={ORDER_OPTIONS}
          value={null}
          ariaLabel={DATA_TEXT.orderQuestion}
          onchange={(order) => void store.chooseOrder(order)}
        />
        <span class="waiting">{DATA_TEXT.orderWaiting}</span>
      </div>
    {:else}
      <FigureList figures={$preview.figures} />
    {/if}
    {#if $preview.new_projects.length > 0}
      <div class="names">
        <span class="lbl">{DATA_TEXT.newProjects}</span>
        <span>{$preview.new_projects.join(", ")}</span>
      </div>
    {/if}
    {#if $preview.new_tags.length > 0}
      <div class="names">
        <span class="lbl">{DATA_TEXT.newTags}</span>
        <span>{$preview.new_tags.join(", ")}</span>
      </div>
    {/if}
    {#if $preview.skipped_lines.length > 0}
      <div class="names">
        <span class="lbl">{DATA_TEXT.skippedRows}</span>
        <ul class="skipped mono">
          {#each $preview.skipped_lines as line (line)}
            <li>{line}</li>
          {/each}
        </ul>
        {#if $preview.skipped_more > 0}
          <span class="waiting">{DataCopy.more($preview.skipped_more)}</span>
        {/if}
      </div>
    {/if}
    <div class="actions">
      <Button
        variant="primary"
        class="go"
        disabled={!$preview.can_import || $busy}
        onclick={() => void store.confirm()}
      >
        {$preview.import_label}
      </Button>
      <Button disabled={$busy} onclick={() => void store.cancel()}>{DATA_TEXT.cancel}</Button>
    </div>
  {/if}
</Dialog>

<style>
  .file {
    font-size: 12px;
    color: var(--muted);
  }
  .ask,
  .names {
    display: flex;
    flex-direction: column;
    gap: 6px;
    align-items: flex-start;
    font-size: 13px;
  }
  .sample,
  .waiting,
  .zone {
    color: var(--muted);
    font-size: 13px;
  }
  .skipped {
    margin: 0;
    padding-left: 18px;
    font-size: 12px;
    max-height: 140px;
    overflow-y: auto;
    align-self: stretch;
  }
  .actions {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
  }
  .actions :global(.go) {
    flex: 1;
  }
</style>
