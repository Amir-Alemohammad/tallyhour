<script lang="ts">
  import { DurationText } from "../../services/DurationText";
  import { WeekTotal } from "../../services/WeekTotal";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { Ticker } from "../../stores/Ticker";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import EntryEditor from "./EntryEditor.svelte";
  import RecentEntries from "./RecentEntries.svelte";
  import TimerBar from "./TimerBar.svelte";

  let {
    tracker,
    catalog,
    ticker,
  }: { tracker: TrackerStore; catalog: CatalogStore; ticker: Ticker } = $props();

  const running = $derived(tracker.running);
  const weekMinutes = $derived(tracker.weekMinutes);
  const now = $derived(ticker.now);

  const total = $derived(WeekTotal.live($weekMinutes, $running?.start_utc_ms ?? null, $now));
</script>

<div class="head">
  <h1 class="h title">Time tracker</h1>
  <div class="lbl">
    This week
    <span class="mono total">{DurationText.hm(total)}</span>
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
