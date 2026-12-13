<script lang="ts">
  import { onMount } from "svelte";
  import { derived } from "svelte/store";
  import Toast from "./components/Toast.svelte";
  import { DARK_QUERY } from "./constants/theme";
  import AppShell from "./layout/AppShell.svelte";
  import { CatalogService } from "./services/CatalogService";
  import { ProjectsService } from "./services/ProjectsService";
  import { TagsService } from "./services/TagsService";
  import { ThemeService } from "./services/ThemeService";
  import { TrackerService } from "./services/TrackerService";
  import PlaceholderScreen from "./screens/PlaceholderScreen.svelte";
  import ProjectsScreen from "./screens/projects/ProjectsScreen.svelte";
  import TrackerScreen from "./screens/tracker/TrackerScreen.svelte";
  import { CatalogStore } from "./stores/CatalogStore";
  import { CatalogSync } from "./stores/CatalogSync";
  import { NavStore } from "./stores/NavStore";
  import { ProjectsStore } from "./stores/ProjectsStore";
  import { TagsStore } from "./stores/TagsStore";
  import { ThemeStore } from "./stores/ThemeStore";
  import { Ticker } from "./stores/Ticker";
  import { ToastStore } from "./stores/ToastStore";
  import { TrackerStore } from "./stores/TrackerStore";

  const toasts = new ToastStore();
  const theme = new ThemeStore(
    new ThemeService(),
    window.matchMedia(DARK_QUERY),
    document.documentElement,
  );
  const nav = new NavStore();
  const ticker = new Ticker();
  const trackerStore = new TrackerStore(new TrackerService(), toasts);
  const catalog = new CatalogStore(new CatalogService(), toasts);
  const sync = new CatalogSync(catalog, trackerStore);
  const projectsStore = new ProjectsStore(new ProjectsService(), toasts, () => void sync.refresh());
  const tagsStore = new TagsStore(new TagsService(), catalog, toasts, () => void sync.refresh());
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
  {#snippet projects()}
    <ProjectsScreen projects={projectsStore} tags={tagsStore} />
  {/snippet}
  {#snippet settings()}
    <PlaceholderScreen title="Settings" />
  {/snippet}
</AppShell>
<Toast store={toasts} />
