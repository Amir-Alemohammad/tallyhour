<script lang="ts">
  import { onMount } from "svelte";
  import { get } from "svelte/store";
  import Button from "../../components/Button.svelte";
  import { SETTINGS_TEXT } from "../../constants/settings";
  import type { BackupStore } from "../../stores/BackupStore";
  import type { ImportStore } from "../../stores/ImportStore";
  import type { MonthOverrideStore } from "../../stores/MonthOverrideStore";
  import type { SettingsStore } from "../../stores/SettingsStore";
  import type { ThemeStore } from "../../stores/ThemeStore";
  import type { ZoneStore } from "../../stores/ZoneStore";
  import type { SettingsForm } from "../../types/generated/SettingsForm";
  import DataCard from "./DataCard.svelte";
  import ImportDialog from "./ImportDialog.svelte";
  import PayCard from "./PayCard.svelte";
  import PreviewCard from "./PreviewCard.svelte";
  import ReportHeaderCard from "./ReportHeaderCard.svelte";
  import RestoreDialog from "./RestoreDialog.svelte";
  import ThemeCard from "./ThemeCard.svelte";
  import TimeZoneCard from "./TimeZoneCard.svelte";
  import TrackingCard from "./TrackingCard.svelte";

  let {
    settings,
    overrides,
    theme,
    zone,
    imports,
    backups,
    onpreviewidle,
  }: {
    settings: SettingsStore;
    overrides: MonthOverrideStore;
    theme: ThemeStore;
    zone: ZoneStore;
    imports: ImportStore;
    backups: BackupStore;
    onpreviewidle: () => void;
  } = $props();

  const form = $derived(settings.form);
  const saved = $derived(settings.saved);
  const errors = $derived(settings.errors);
  const preview = $derived(settings.preview);
  const databasePath = $derived(settings.databasePath);
  const importBusy = $derived(imports.busy);
  const backupBusy = $derived(backups.busy);

  const change = (patch: Partial<SettingsForm>) => void settings.change(patch);

  let failed = $state(false);

  async function loadForm() {
    failed = false;
    await settings.load();
    failed = get(settings.form) === null;
  }

  onMount(() => {
    void loadForm();
    void overrides.load();
  });
</script>

<h1 class="h title">{SETTINGS_TEXT.title}</h1>
{#if $form && $saved}
  <div class="cols">
    <div class="left">
      <PayCard form={$form} saved={$saved} errors={$errors} {overrides} onchange={change} />
      <ReportHeaderCard form={$form} onchange={change} />
    </div>
    <div class="right">
      <PreviewCard preview={$preview} />
      <TrackingCard
        form={$form}
        saved={$saved}
        errors={$errors}
        onchange={change}
        {onpreviewidle}
      />
      <ThemeCard {theme} />
      <TimeZoneCard {zone} />
      <DataCard
        path={$databasePath}
        busy={$importBusy || $backupBusy}
        onimport={() => void imports.pick()}
        onbackup={() => void backups.save()}
        onrestore={() => void backups.pickRestore()}
      />
    </div>
  </div>
{:else if failed}
  <div class="failed">
    <span>{SETTINGS_TEXT.loadFailed}</span>
    <Button onclick={loadForm}>{SETTINGS_TEXT.retry}</Button>
  </div>
{/if}

<ImportDialog store={imports} />
<RestoreDialog store={backups} />

<style>
  .failed {
    display: flex;
    align-items: center;
    gap: 12px;
    color: var(--muted);
  }
  .title {
    font-size: 24px;
  }
  .cols {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    align-items: flex-start;
  }
  .left {
    flex: 3 1 440px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .right {
    flex: 2 1 300px;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
</style>
