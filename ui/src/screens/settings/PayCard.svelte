<script lang="ts">
  import Card from "../../components/Card.svelte";
  import Segmented from "../../components/Segmented.svelte";
  import Switch from "../../components/Switch.svelte";
  import TextField from "../../components/TextField.svelte";
  import {
    CURRENCY_OPTIONS,
    OVERTIME_OPTIONS,
    PAY_MODE_OPTIONS,
    ROUNDING_OPTIONS,
    SETTINGS_TEXT,
  } from "../../constants/settings";
  import { SettingsCopy } from "../../services/SettingsCopy";
  import type { MonthOverrideStore } from "../../stores/MonthOverrideStore";
  import type { SettingsForm } from "../../types/generated/SettingsForm";
  import type { FieldErrors } from "../../types/settings";
  import MonthOverrides from "./MonthOverrides.svelte";

  let {
    form,
    saved,
    errors,
    overrides,
    onchange,
  }: {
    form: SettingsForm;
    saved: SettingsForm;
    errors: FieldErrors;
    overrides: MonthOverrideStore;
    onchange: (patch: Partial<SettingsForm>) => void;
  } = $props();
</script>

<Card padding="20px 22px">
  <div class="stack">
    <div>
      <h2 class="h head">{SETTINGS_TEXT.payTitle}</h2>
      <p class="help">{SETTINGS_TEXT.payHelp}</p>
    </div>
    <div class="group">
      <span class="lbl">{SETTINGS_TEXT.paidBy}</span>
      <Segmented
        options={PAY_MODE_OPTIONS}
        value={form.pay_mode}
        ariaLabel={SETTINGS_TEXT.paidBy}
        onchange={(pay_mode) => onchange({ pay_mode })}
      />
    </div>
    <div class="group">
      <span class="lbl">{SETTINGS_TEXT.currency}</span>
      <Segmented
        options={CURRENCY_OPTIONS}
        value={form.currency}
        ariaLabel={SETTINGS_TEXT.currency}
        onchange={(currency) => onchange({ currency })}
      />
    </div>
    <div class="row">
      <div class="grow">
        <TextField
          id="pay-amount"
          label={SettingsCopy.amountLabel(form.pay_mode, form.currency)}
          value={form.amount}
          error={errors.amount}
          mono
          inputmode="decimal"
          onchange={(amount) => onchange({ amount })}
        />
      </div>
      <div class="grow">
        <TextField
          id="pay-required-hours"
          label={SETTINGS_TEXT.requiredHours}
          value={form.required_hours}
          error={errors.required_hours}
          mono
          inputmode="numeric"
          onchange={(required_hours) => onchange({ required_hours })}
        />
      </div>
    </div>
    <MonthOverrides store={overrides} defaultHours={saved.required_hours} />
    <div class="group">
      <span class="lbl">{SETTINGS_TEXT.overtime}</span>
      <Segmented
        options={OVERTIME_OPTIONS}
        value={form.overtime}
        ariaLabel={SETTINGS_TEXT.overtime}
        onchange={(overtime) => onchange({ overtime })}
      />
    </div>
    {#if form.pay_mode === "monthly"}
      <div class="toggle">
        <Switch
          checked={form.deduct_missing}
          label={SETTINGS_TEXT.deduct}
          onchange={(deduct_missing) => onchange({ deduct_missing })}
        />
      </div>
    {/if}
    <div class="group">
      <span class="lbl">{SETTINGS_TEXT.rounding}</span>
      <Segmented
        options={ROUNDING_OPTIONS}
        value={form.rounding}
        ariaLabel={SETTINGS_TEXT.rounding}
        onchange={(rounding) => onchange({ rounding })}
      />
    </div>
  </div>
</Card>

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  .head {
    font-size: 17px;
  }
  .help {
    margin: 4px 0 0;
    color: var(--muted);
    font-size: 13px;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
  }
  .toggle {
    display: flex;
    align-items: center;
    min-height: 44px;
  }
  .grow {
    flex: 1 1 180px;
  }
</style>
