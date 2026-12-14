<script lang="ts">
  import Toast from "./components/Toast.svelte";
  import { DARK_QUERY } from "./constants/theme";
  import AppShell from "./layout/AppShell.svelte";
  import CalendarScreen from "./screens/calendar/CalendarScreen.svelte";
  import IdleDialog from "./screens/idle/IdleDialog.svelte";
  import ProjectsScreen from "./screens/projects/ProjectsScreen.svelte";
  import ReportsScreen from "./screens/reports/ReportsScreen.svelte";
  import SettingsScreen from "./screens/settings/SettingsScreen.svelte";
  import TrackerScreen from "./screens/tracker/TrackerScreen.svelte";
  import { AppControlService } from "./services/AppControlService";
  import { BackendEvents } from "./services/BackendEvents";
  import { BackupService } from "./services/BackupService";
  import { CalendarWeekService } from "./services/CalendarWeekService";
  import { CatalogService } from "./services/CatalogService";
  import { ExportService } from "./services/ExportService";
  import { IdleSample } from "./services/IdleSample";
  import { IdleService } from "./services/IdleService";
  import { ImportService } from "./services/ImportService";
  import { MonthOverrideService } from "./services/MonthOverrideService";
  import { ProjectsService } from "./services/ProjectsService";
  import { QuitShortcut } from "./services/QuitShortcut";
  import { ReportsService } from "./services/ReportsService";
  import { SettingsService } from "./services/SettingsService";
  import { TagsService } from "./services/TagsService";
  import { ThemeService } from "./services/ThemeService";
  import { ZoneService } from "./services/ZoneService";
  import { TrackerService } from "./services/TrackerService";
  import { BackupStore } from "./stores/BackupStore";
  import { CalendarStore } from "./stores/CalendarStore";
  import { CatalogStore } from "./stores/CatalogStore";
  import { CatalogSync } from "./stores/CatalogSync";
  import { DataSync } from "./stores/DataSync";
  import { DayWatch } from "./stores/DayWatch";
  import { ErrorReporter } from "./stores/ErrorReporter";
  import { EventWiring } from "./stores/EventWiring";
  import { ExportStore } from "./stores/ExportStore";
  import { IdleStore } from "./stores/IdleStore";
  import { ImportStore } from "./stores/ImportStore";
  import { MonthOverrideStore } from "./stores/MonthOverrideStore";
  import { NavStore } from "./stores/NavStore";
  import { ProjectsStore } from "./stores/ProjectsStore";
  import { ReportPeriodStore } from "./stores/ReportPeriodStore";
  import { ReportsStore } from "./stores/ReportsStore";
  import { SettingsStore } from "./stores/SettingsStore";
  import { TagsStore } from "./stores/TagsStore";
  import { ThemeStore } from "./stores/ThemeStore";
  import { Ticker } from "./stores/Ticker";
  import { TimerSync } from "./stores/TimerSync";
  import { ToastStore } from "./stores/ToastStore";
  import { TrackerStore } from "./stores/TrackerStore";
  import { ViewReloader } from "./stores/ViewReloader";
  import { ZoneStore } from "./stores/ZoneStore";
  import { onMount } from "svelte";
  import { derived, get } from "svelte/store";

  const toasts = new ToastStore();
  const theme = new ThemeStore(
    new ThemeService(),
    window.matchMedia(DARK_QUERY),
    document.documentElement,
  );
  const nav = new NavStore();
  const ticker = new Ticker();
  const reportsService = new ReportsService();
  const reportPeriod = new ReportPeriodStore(reportsService, toasts);
  const reportsStore = new ReportsStore(reportsService, reportPeriod, toasts);
  const exporter = new ExportStore(new ExportService(), () => reportsStore.scope(), toasts);
  const calendarStore = new CalendarStore(new CalendarWeekService(), toasts);
  const views = new ViewReloader([reportsStore, calendarStore]);
  const trackerStore = new TrackerStore(new TrackerService(), toasts, () => views.reload());
  const timerSync = new TimerSync(trackerStore, views);
  const idle = new IdleStore(new IdleService(), toasts, () => void timerSync.refresh());
  const wiring = new EventWiring(new BackendEvents(), timerSync, idle, toasts);
  const dayWatch = new DayWatch(ticker, timerSync);
  const appControl = new AppControlService();
  const errors = new ErrorReporter(toasts);
  const catalog = new CatalogStore(new CatalogService(), toasts);
  const sync = new CatalogSync(catalog, trackerStore, () => views.reload());
  const projectsStore = new ProjectsStore(new ProjectsService(), toasts, () => void sync.refresh());
  const tagsStore = new TagsStore(new TagsService(), catalog, toasts, () => void sync.refresh());
  const settingsStore = new SettingsStore(new SettingsService(), toasts, reportPeriod.period);
  const zone = new ZoneStore(new ZoneService(), toasts, () => {
    trackerStore.resetManualDate();
    views.reload();
    void timerSync.refresh();
    void settingsStore.refreshPreview();
    void reportPeriod.load();
  });
  const overridesStore = new MonthOverrideStore(new MonthOverrideService(), toasts, () => {
    void settingsStore.refreshPreview();
    void reportsStore.reload();
  });
  // Imported entries change the catalog, the tracker, the views and the salary preview.
  function refreshAfterImport() {
    void sync.refresh();
    void settingsStore.refreshPreview();
  }
  // A restore already reloads the tracker, views and idle prompt through Rust's `timer-changed`.
  const dataSync = new DataSync([catalog, settingsStore, theme, overridesStore, zone], errors);
  const imports = new ImportStore(new ImportService(), toasts, refreshAfterImport);
  const backups = new BackupStore(new BackupService(), toasts, () => void dataSync.refresh());
  const runningStartMs = derived(trackerStore.running, (entry) => entry?.start_utc_ms ?? null);

  onMount(() => {
    void theme.load();
    void zone.load().then(() => {
      trackerStore.resetManualDate();
      void trackerStore.load();
    });
    void catalog.load();
    void idle.load();
    const stopDayWatch = dayWatch.start();
    const stopWiring = wiring.watch();
    return () => {
      stopDayWatch();
      stopWiring();
    };
  });

  function quitOnShortcut(event: KeyboardEvent) {
    if (!QuitShortcut.matches(event)) return;
    event.preventDefault();
    void errors.run(() => appControl.quit());
  }

  const previewIdle = () => idle.preview(IdleSample.preview(Date.now(), get(trackerStore.running)));
</script>

<svelte:window onkeydown={quitOnShortcut} />

<AppShell {nav} {theme} {ticker} {runningStartMs}>
  {#snippet tracker()}
    <TrackerScreen tracker={trackerStore} {catalog} {ticker} {zone} />
  {/snippet}
  {#snippet calendar()}
    <CalendarScreen
      calendar={calendarStore}
      tracker={trackerStore}
      {catalog}
      {ticker}
      onopentracker={() => nav.screen.set("tracker")}
    />
  {/snippet}
  {#snippet reports()}
    <ReportsScreen
      reports={reportsStore}
      period={reportPeriod}
      overrides={overridesStore}
      tracker={trackerStore}
      {catalog}
      {exporter}
    />
  {/snippet}
  {#snippet projects()}
    <ProjectsScreen projects={projectsStore} tags={tagsStore} />
  {/snippet}
  {#snippet settings()}
    <SettingsScreen
      settings={settingsStore}
      overrides={overridesStore}
      {theme}
      {zone}
      {imports}
      {backups}
      onpreviewidle={previewIdle}
    />
  {/snippet}
</AppShell>
<Toast store={toasts} />
<IdleDialog {idle} />
