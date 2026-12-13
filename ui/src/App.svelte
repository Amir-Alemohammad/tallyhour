<script lang="ts">
  import { onMount } from "svelte";
  import { readable } from "svelte/store";
  import Toast from "./components/Toast.svelte";
  import { DARK_QUERY } from "./constants/theme";
  import AppShell from "./layout/AppShell.svelte";
  import { ThemeService } from "./services/ThemeService";
  import { NavStore } from "./stores/NavStore";
  import { ThemeStore } from "./stores/ThemeStore";
  import { Ticker } from "./stores/Ticker";
  import { ToastStore } from "./stores/ToastStore";

  const toasts = new ToastStore();
  const theme = new ThemeStore(
    new ThemeService(),
    window.matchMedia(DARK_QUERY),
    document.documentElement,
  );
  const nav = new NavStore();
  const ticker = new Ticker();
  const runningStartMs = readable<number | null>(null);

  onMount(() => {
    void theme.load();
  });
</script>

<AppShell {nav} {theme} {ticker} {runningStartMs}>
  {#snippet tracker()}
    <h1 class="h">Time tracker</h1>
  {/snippet}
</AppShell>
<Toast store={toasts} />
