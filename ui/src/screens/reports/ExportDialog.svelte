<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Checkbox from "../../components/Checkbox.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import DialogHead from "../../components/DialogHead.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import { EXPORT_TEXT, FORMAT_OPTIONS, KIND_OPTIONS, OPTION_KEYS } from "../../constants/export";
  import { ExportCopy } from "../../services/ExportCopy";
  import type { ExportStore } from "../../stores/ExportStore";
  import type { GroupBy } from "../../types/generated/GroupBy";
  import ExportPreviewPane from "./ExportPreviewPane.svelte";

  let {
    store,
    periodLabel,
    groupBy,
    onchangeperiod,
  }: {
    store: ExportStore;
    periodLabel: string;
    groupBy: GroupBy;
    onchangeperiod: () => void;
  } = $props();

  const open = $derived(store.open);
  const format = $derived(store.format);
  const kind = $derived(store.kind);
  const options = $derived(store.options);
  const preview = $derived(store.preview);
  const saving = $derived(store.saving);
  const close = () => store.hide();
</script>

<Dialog open={$open} title={EXPORT_TEXT.title} onclose={close} maxWidth="1000px" flush>
  <div class="split">
    <div class="left">
      <DialogHead title={EXPORT_TEXT.title} onclose={close} />
      <div class="field">
        <span class="lbl">{EXPORT_TEXT.formatLabel}</span>
        <Segmented
          options={FORMAT_OPTIONS}
          value={$format}
          onchange={(value) => store.setFormat(value)}
          ariaLabel={EXPORT_TEXT.formatLabel}
        />
      </div>
      <div class="field">
        <span class="lbl">{EXPORT_TEXT.kindLabel}</span>
        <Segmented
          options={KIND_OPTIONS}
          value={$kind}
          onchange={(value) => store.setKind(value)}
          ariaLabel={EXPORT_TEXT.kindLabel}
        />
      </div>
      <div class="field tight">
        <span class="lbl">{EXPORT_TEXT.periodLabel}</span>
        <button type="button" class="btn period" onclick={onchangeperiod}>
          {periodLabel}
          <span class="change">{EXPORT_TEXT.change}</span>
        </button>
      </div>
      <div class="options">
        {#each OPTION_KEYS as key (key)}
          {@const locked = $preview?.locked === key}
          <Checkbox
            label={ExportCopy.optionLabel(key, groupBy)}
            checked={locked || $options[key]}
            disabled={locked}
            onchange={() => store.toggle(key)}
          />
        {/each}
      </div>
      <div class="file">
        {EXPORT_TEXT.filtersLine}
        <span class="mono">{$preview?.file_name ?? ""}</span>
      </div>
      <div class="buttons">
        <Button variant="primary" class="grow" disabled={$saving} onclick={() => store.save()}>
          {ExportCopy.downloadLabel($format)}
        </Button>
        <Button onclick={close}>{EXPORT_TEXT.close}</Button>
      </div>
    </div>
    <ExportPreviewPane preview={$preview} />
  </div>
</Dialog>

<style>
  .split {
    display: flex;
    flex-wrap: wrap;
  }
  .left {
    flex: 1 1 320px;
    padding: 22px 24px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .field {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .field.tight {
    gap: 6px;
  }
  .period {
    width: 100%;
    justify-content: space-between;
  }
  .change {
    color: var(--accent);
    font-size: 13px;
  }
  .options {
    display: flex;
    flex-direction: column;
    gap: 8px;
    font-size: 13px;
  }
  .options :global(.toggle-row) {
    min-height: 30px;
    font-size: 13px;
  }
  .file {
    font-size: 12px;
    color: var(--muted);
  }
  .buttons {
    display: flex;
    gap: 10px;
    margin-top: auto;
    flex-wrap: wrap;
  }
  .buttons :global(.grow) {
    flex: 1;
  }
</style>
