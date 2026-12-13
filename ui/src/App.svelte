<script lang="ts">
  import { onMount } from "svelte";
  import { derived } from "svelte/store";
  import Toast from "./components/Toast.svelte";
  import { DARK_QUERY } from "./constants/theme";
  import AppShell from "./layout/AppShell.svelte";
  import { CatalogService } from "./services/CatalogService";
  import { ThemeService } from "./services/ThemeService";
  import { TrackerService } from "./services/TrackerService";
  import TrackerScreen from "./screens/tracker/TrackerScreen.svelte";
  import { CatalogStore } from "./stores/CatalogStore";
  import { NavStore } from "./stores/NavStore";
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
</AppShell>
<Toast store={toasts} />
