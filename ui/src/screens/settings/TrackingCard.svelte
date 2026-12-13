<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Card from "../../components/Card.svelte";
  import Switch from "../../components/Switch.svelte";
  import TextField from "../../components/TextField.svelte";
  import TimeField from "../../components/TimeField.svelte";
  import { IDLE_TEXT } from "../../constants/idle";
  import { SETTINGS_TEXT } from "../../constants/settings";
  import { SettingsCopy } from "../../services/SettingsCopy";
  import type { SettingsForm } from "../../types/generated/SettingsForm";
  import type { FieldErrors } from "../../types/settings";

  let {
    form,
    saved,
    errors,
    onchange,
    onpreviewidle,
  }: {
    form: SettingsForm;
    saved: SettingsForm;
    errors: FieldErrors;
    onchange: (patch: Partial<SettingsForm>) => void;
    onpreviewidle: () => void;
  } = $props();
</script>

<Card padding="20px 22px">
  <div class="stack">
    <h2 class="h head">{SETTINGS_TEXT.trackingTitle}</h2>
    <div class="row">
      <Switch
        compact
        checked={form.idle_prompt}
        label={SettingsCopy.idleLabel(saved.idle_minutes)}
        onchange={(idle_prompt) => onchange({ idle_prompt })}
      />
      <TextField
        id="tracking-idle"
        label={SETTINGS_TEXT.idleField}
        labelHidden
        width="64px"
        mono
        inputmode="numeric"
        value={form.idle_minutes}
        error={errors.idle_minutes}
        onchange={(idle_minutes) => onchange({ idle_minutes })}
      />
    </div>
    <div class="row">
      <Switch
        compact
        checked={form.start_reminder}
        label={SettingsCopy.reminderLabel(saved.reminder_time)}
        onchange={(start_reminder) => onchange({ start_reminder })}
      />
      <div class="time">
        <TimeField
          id="tracking-reminder"
          ariaLabel={SETTINGS_TEXT.reminderField}
          value={form.reminder_time}
          onchange={(reminder_time) => onchange({ reminder_time })}
        />
        {#if errors.reminder_time}
          <span class="err" role="alert">{errors.reminder_time}</span>
        {/if}
      </div>
    </div>
    <div class="row">
      <Switch
        compact
        checked={form.long_timer_warning}
        label={SettingsCopy.longTimerLabel(saved.long_timer_hours)}
        onchange={(long_timer_warning) => onchange({ long_timer_warning })}
      />
      <TextField
        id="tracking-long-timer"
        label={SETTINGS_TEXT.longTimerField}
        labelHidden
        width="64px"
        mono
        inputmode="numeric"
        value={form.long_timer_hours}
        error={errors.long_timer_hours}
        onchange={(long_timer_hours) => onchange({ long_timer_hours })}
      />
    </div>
    <Switch
      compact
      checked={form.show_in_top_bar}
      label={SETTINGS_TEXT.showInTopBar}
      onchange={(show_in_top_bar) => onchange({ show_in_top_bar })}
    />
    <Button class="preview" onclick={onpreviewidle}>{IDLE_TEXT.preview}</Button>
  </div>
</Card>

<style>
  .stack :global(.preview) {
    align-self: flex-start;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .head {
    font-size: 17px;
  }
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }
  .time {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  .err {
    color: var(--danger);
    font-size: 12px;
  }
</style>
