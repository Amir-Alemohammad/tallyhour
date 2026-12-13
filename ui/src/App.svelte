<script lang="ts">
  import { onMount } from "svelte";
  import { derived } from "svelte/store";
  import Toast from "./components/Toast.svelte";
  import { DARK_QUERY } from "./constants/theme";
  import AppShell from "./layout/AppShell.svelte";
  import { ExportService } from "./services/ExportService";
  import { CalendarWeekService } from "./services/CalendarWeekService";
  import { CatalogService } from "./services/CatalogService";
  import { MonthOverrideService } from "./services/MonthOverrideService";
  import { ProjectsService } from "./services/ProjectsService";
  import { ReportsService } from "./services/ReportsService";
  import { SettingsService } from "./services/SettingsService";
  import { TagsService } from "./services/TagsService";
  import { ThemeService } from "./services/ThemeService";
  import { TrackerService } from "./services/TrackerService";
  import CalendarScreen from "./screens/calendar/CalendarScreen.svelte";
  import ProjectsScreen from "./screens/projects/ProjectsScreen.svelte";
  import ReportsScreen from "./screens/reports/ReportsScreen.svelte";
  import SettingsScreen from "./screens/settings/SettingsScreen.svelte";
  import TrackerScreen from "./screens/tracker/TrackerScreen.svelte";
  import { CalendarStore } from "./stores/CalendarStore";
  import { CatalogStore } from "./stores/CatalogStore";
  import { ExportStore } from "./stores/ExportStore";
  import { CatalogSync } from "./stores/CatalogSync";
  import { MonthOverrideStore } from "./stores/MonthOverrideStore";
  import { NavStore } from "./stores/NavStore";
  import { ProjectsStore } from "./stores/ProjectsStore";
  import { ReportPeriodStore } from "./stores/ReportPeriodStore";
  import { ReportsStore } from "./stores/ReportsStore";
  import { SettingsStore } from "./stores/SettingsStore";
  import { TagsStore } from "./stores/TagsStore";
  import { ThemeStore } from "./stores/ThemeStore";
  import { Ticker } from "./stores/Ticker";
  import { ToastStore } from "./stores/ToastStore";
  import { TrackerStore } from "./stores/TrackerStore";
  import { ViewReloader } from "./stores/ViewReloader";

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
  const catalog = new CatalogStore(new CatalogService(), toasts);
  const sync = new CatalogSync(catalog, trackerStore, () => views.reload());
  const projectsStore = new ProjectsStore(new ProjectsService(), toasts, () => void sync.refresh());
  const tagsStore = new TagsStore(new TagsService(), catalog, toasts, () => void sync.refresh());
  const settingsStore = new SettingsStore(new SettingsService(), toasts, reportPeriod.period);
  const overridesStore = new MonthOverrideStore(new MonthOverrideService(), toasts, () => {
    void settingsStore.refreshPreview();
    void reportsStore.reload();
  });
  const runningStartMs = derived(trackerStore.running, (entry) => entry?.start_utc_ms ?? null);

  onMount(() => {
    void theme.load();
    void catalog.load();
    void trackerStore.load();
  });
</script>

<AppShell {nav} {theme} {ticker} {runningStartMs}>
  {#snippet tracker()}
    <TrackerScreen tracker={trackerStore} {catalog} {ticker} />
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
    <SettingsScreen settings={settingsStore} overrides={overridesStore} {theme} />
  {/snippet}
</AppShell>
<Toast store={toasts} />
