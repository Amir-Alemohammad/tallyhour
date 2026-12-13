<script lang="ts">
  import { SETTINGS_TEXT } from "../../constants/settings";
  import { SettingsCopy } from "../../services/SettingsCopy";
  import type { SalaryPreview } from "../../types/generated/SalaryPreview";

  let { preview }: { preview: SalaryPreview | null } = $props();
</script>

{#if preview}
  <div class="card ok">
    <span class="title">{SettingsCopy.previewTitle(preview.period_label)}</span>
    <div class="line">
      <span class="muted">{SETTINGS_TEXT.previewWorked}</span>
      <span class="mono">{preview.worked} / {preview.required}</span>
    </div>
    <div class="line">
      <span class="muted">{SETTINGS_TEXT.previewRate}</span>
      <span class="mono">{preview.hourly_rate}</span>
    </div>
    <div class="line">
      <span class="muted">{preview.regular_label}</span>
      <span class="mono">{preview.regular_pay}</span>
    </div>
    <div class="line">
      <span class="muted">
        {SettingsCopy.overtimeLine(preview.overtime_hours, preview.overtime_factor)}
      </span>
      <span class="mono">{preview.overtime_pay}</span>
    </div>
    <div class="line total">
      <span>{SETTINGS_TEXT.previewTotal}</span>
      <span class="mono sum">{preview.total}</span>
    </div>
    <span class="note">{SETTINGS_TEXT.previewFootnote}</span>
  </div>
{/if}

<style>
  .ok {
    padding: 20px 22px;
    background: var(--okSoft);
    border-color: transparent;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .title {
    font-weight: 600;
  }
  .line {
    display: flex;
    justify-content: space-between;
    gap: 10px;
    font-size: 13px;
  }
  .muted,
  .note {
    color: var(--muted);
  }
  .total {
    font-size: 15px;
    font-weight: 700;
    border-top: 1px solid var(--line);
    padding-top: 10px;
  }
  .sum {
    color: var(--ok);
  }
  .note {
    font-size: 12px;
  }
</style>
