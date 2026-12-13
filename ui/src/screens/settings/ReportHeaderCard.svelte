<script lang="ts">
  import Card from "../../components/Card.svelte";
  import TextField from "../../components/TextField.svelte";
  import { SETTINGS_TEXT } from "../../constants/settings";
  import type { SettingsForm } from "../../types/generated/SettingsForm";

  let { form, onchange }: { form: SettingsForm; onchange: (patch: Partial<SettingsForm>) => void } =
    $props();
</script>

<Card padding="20px 22px">
  <div class="stack">
    <h2 class="h head">{SETTINGS_TEXT.headerTitle}</h2>
    <div class="row">
      <div class="grow">
        <TextField
          id="header-name"
          label={SETTINGS_TEXT.yourName}
          value={form.your_name}
          onchange={(your_name) => onchange({ your_name })}
        />
      </div>
      <div class="grow">
        <TextField
          id="header-manager"
          label={SETTINGS_TEXT.manager}
          value={form.manager_name}
          onchange={(manager_name) => onchange({ manager_name })}
        />
      </div>
    </div>
  </div>
</Card>

<style>
  .stack {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .head {
    font-size: 17px;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
  }
  .grow {
    flex: 1 1 180px;
  }
</style>
