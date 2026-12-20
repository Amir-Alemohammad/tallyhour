<script lang="ts">
  import Button from "../../components/Button.svelte";
  import IconButton from "../../components/IconButton.svelte";
  import MonthPicker from "../../components/MonthPicker.svelte";
  import TextField from "../../components/TextField.svelte";
  import { SETTINGS_TEXT } from "../../constants/settings";
  import { AppClock } from "../../services/AppClock";
  import { MonthText } from "../../services/MonthText";
  import { SettingsCopy } from "../../services/SettingsCopy";
  import type { MonthOverrideStore } from "../../stores/MonthOverrideStore";
  import type { MonthOverrideView } from "../../types/generated/MonthOverrideView";

  let { store, defaultHours }: { store: MonthOverrideStore; defaultHours: string } = $props();

  const rows = $derived(store.rows);
  const error = $derived(store.error);
  const pending = $derived(store.pending);

  function shownHours(row: MonthOverrideView): string {
    if ($error?.yearMonth === row.year_month) return $error.text;
    return $pending[row.year_month] ?? String(row.hours);
  }

  let adding = $state(false);
  let month = $state("");
  let hours = $state("");

  function openAdd() {
    month = MonthText.of(AppClock.current().today());
    hours = defaultHours;
    store.clearError(null);
    adding = true;
  }

  function cancel() {
    store.clearError(null);
    adding = false;
  }

  async function submit() {
    if (await store.add(month, hours)) adding = false;
  }
</script>

<div class="block">
  <div>
    <h3 class="sub">{SETTINGS_TEXT.overridesTitle}</h3>
    <p class="help">{SETTINGS_TEXT.overridesHelp}</p>
  </div>
  {#if $rows.length > 0}
    <div class="cols lbl">
      <span class="month">{SETTINGS_TEXT.monthColumn}</span>
      <span>{SETTINGS_TEXT.hoursColumn}</span>
    </div>
  {/if}
  {#each $rows as row (row.year_month)}
    {@const label = MonthText.label(row.year_month)}
    <div class="row">
      <span class="month">{label}</span>
      <TextField
        id="override-{row.year_month}"
        label={SettingsCopy.overrideHoursLabel(label)}
        labelHidden
        width="90px"
        mono
        inputmode="numeric"
        value={shownHours(row)}
        error={$error?.yearMonth === row.year_month ? $error.message : null}
        onchange={(value) => store.setHours(row.year_month, value)}
      />
      <IconButton
        label={SettingsCopy.removeMonth(label)}
        tone="destructive"
        icon="trash"
        size="sm"
        onclick={() => store.remove(row.year_month)}
      />
    </div>
  {/each}
  {#if adding}
    <div class="row">
      <MonthPicker
        value={month}
        ariaLabel={SETTINGS_TEXT.monthPicker}
        onpick={(picked) => (month = picked)}
      />
      <TextField
        id="override-new-hours"
        label={SETTINGS_TEXT.hoursColumn}
        labelHidden
        width="90px"
        mono
        inputmode="numeric"
        value={hours}
        error={$error && $error.yearMonth === null ? $error.message : null}
        onchange={(value) => (hours = value)}
      />
      <Button variant="primary" onclick={submit}>{SETTINGS_TEXT.add}</Button>
      <Button onclick={cancel}>{SETTINGS_TEXT.cancel}</Button>
    </div>
  {:else}
    <div class="start"><Button onclick={openAdd}>{SETTINGS_TEXT.addMonth}</Button></div>
  {/if}
</div>

<style>
  .block {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .sub {
    margin: 0;
    font-size: 14px;
    font-weight: 600;
  }
  .help {
    margin: 4px 0 0;
    color: var(--muted);
    font-size: 13px;
  }
  .cols,
  .row {
    display: flex;
    align-items: flex-start;
    gap: 12px;
  }
  .row {
    flex-wrap: wrap;
  }
  .month {
    min-width: 110px;
    padding-top: 10px;
    font-weight: 600;
  }
  .cols .month {
    padding-top: 0;
  }
  .start {
    align-self: flex-start;
  }
</style>
