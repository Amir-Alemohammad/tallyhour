<script lang="ts">
  import { DurationText } from "../../services/DurationText";
  import { WeekTotal } from "../../services/WeekTotal";
  import { ZoneCopy } from "../../services/ZoneCopy";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { Ticker } from "../../stores/Ticker";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import type { ZoneStore } from "../../stores/ZoneStore";
  import EntryEditor from "./EntryEditor.svelte";
  import RecentEntries from "./RecentEntries.svelte";
  import TimerBar from "./TimerBar.svelte";

  let {
    tracker,
    catalog,
    ticker,
    zone,
  }: { tracker: TrackerStore; catalog: CatalogStore; ticker: Ticker; zone: ZoneStore } = $props();

  const running = $derived(tracker.running);
  const weekSeconds = $derived(tracker.weekSeconds);
  const now = $derived(ticker.now);
  const zoneView = $derived(zone.view);

  const total = $derived(WeekTotal.live($weekSeconds, $running?.start_utc_ms ?? null, $now));
</script>

<div class="head">
  <h1 class="h title">Time tracker</h1>
  {#if $zoneView && !$zoneView.is_system}
    <span class="lbl zone">{ZoneCopy.timesIn($zoneView.name)}</span>
  {/if}
  <div class="lbl">
    This week
    <span class="mono total">{DurationText.hmsOfSeconds(total)}</span>
  </div>
</div>
<TimerBar {tracker} {catalog} {ticker} />
<h2 class="h recent">Recent entries</h2>
<RecentEntries {tracker} />
<EntryEditor {tracker} {catalog} />

<style>
  .head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .title {
    font-size: 24px;
  }
  .zone {
    margin-right: auto;
  }
  .total {
    color: var(--text);
    font-size: 15px;
    margin-left: 6px;
  }
  .recent {
    font-size: 16px;
    margin-top: 4px;
  }
</style>
