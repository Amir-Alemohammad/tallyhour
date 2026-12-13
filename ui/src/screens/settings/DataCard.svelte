<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Card from "../../components/Card.svelte";
  import { SETTINGS_TEXT } from "../../constants/settings";

  let {
    path,
    busy,
    onimport,
    onbackup,
    onrestore,
  }: {
    path: string;
    busy: boolean;
    onimport: () => void;
    onbackup: () => void;
    onrestore: () => void;
  } = $props();
</script>

<Card padding="20px 22px">
  <div class="stack">
    <h2 class="h head">{SETTINGS_TEXT.dataTitle}</h2>
    <div>
      <span class="lbl">{SETTINGS_TEXT.database}</span>
      <div class="mono path">{path}</div>
    </div>
    <div class="buttons">
      <Button disabled={busy} onclick={onimport}>{SETTINGS_TEXT.importCsv}</Button>
      <Button disabled={busy} onclick={onbackup}>{SETTINGS_TEXT.backup}</Button>
      <Button disabled={busy} onclick={onrestore}>{SETTINGS_TEXT.restore}</Button>
    </div>
    <span class="note">{SETTINGS_TEXT.dataNote}</span>
  </div>
</Card>

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  .head {
    font-size: 17px;
  }
  .path {
    font-size: 12px;
    margin-top: 4px;
  }
  .buttons {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .note {
    font-size: 12px;
    color: var(--muted);
  }
</style>
