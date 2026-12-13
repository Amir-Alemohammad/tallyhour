<script lang="ts">
  import type { ExportPreview } from "../../types/generated/ExportPreview";
  import PagePreview from "./PagePreview.svelte";

  let { preview }: { preview: ExportPreview | null } = $props();
</script>

<div class="pane">
  {#if preview?.page}
    <PagePreview page={preview.page} />
  {:else if preview?.text != null}
    <pre class="mono">{preview.text}</pre>
  {/if}
</div>

<style>
  .pane {
    flex: 1 1 420px;
    background: var(--raise);
    padding: 22px;
    display: flex;
    justify-content: center;
    min-width: 0;
  }
  pre {
    margin: 0;
    width: 100%;
    max-height: 520px;
    overflow: auto;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: 8px;
    padding: 14px;
    font-size: 11px;
    line-height: 1.5;
    white-space: pre;
    align-self: flex-start;
    box-sizing: border-box;
  }
</style>
