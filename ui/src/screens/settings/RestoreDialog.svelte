<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { DATA_TEXT } from "../../constants/data";
  import type { BackupStore } from "../../stores/BackupStore";
  import FigureList from "./FigureList.svelte";

  let { store }: { store: BackupStore } = $props();

  const restore = $derived(store.restore);
  const busy = $derived(store.busy);
</script>

<Dialog
  open={$restore !== null}
  title={DATA_TEXT.restoreTitle}
  maxWidth="520px"
  closeDisabled={$busy}
  onclose={() => void store.cancelRestore()}
>
  {#if $restore}
    <span class="mono file">{$restore.file_name}</span>
    <FigureList figures={$restore.figures} />
    <p class="warning">{$restore.warning}</p>
    <div class="actions">
      <Button
        variant="stop"
        class="go"
        disabled={$busy}
        onclick={() => void store.confirmRestore()}
      >
        {DATA_TEXT.replaceAll}
      </Button>
      <Button disabled={$busy} onclick={() => void store.cancelRestore()}>
        {DATA_TEXT.cancel}
      </Button>
    </div>
  {/if}
</Dialog>

<style>
  .file {
    font-size: 12px;
    color: var(--muted);
  }
  .warning {
    margin: 0;
    font-size: 13px;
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
