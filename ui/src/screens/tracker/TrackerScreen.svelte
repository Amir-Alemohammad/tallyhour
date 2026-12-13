<script lang="ts">
  import { DurationText } from "../../services/DurationText";
  import { MS_PER_SECOND, SECONDS_PER_MINUTE } from "../../constants/time";
  import type { CatalogStore } from "../../stores/CatalogStore";
  import type { Ticker } from "../../stores/Ticker";
  import type { TrackerStore } from "../../stores/TrackerStore";
  import TimerBar from "./TimerBar.svelte";

  let {
    tracker,
    catalog,
    ticker,
  }: { tracker: TrackerStore; catalog: CatalogStore; ticker: Ticker } = $props();

  const running = $derived(tracker.running);
  const weekMinutes = $derived(tracker.weekMinutes);
  const now = $derived(ticker.now);

  const runningMinutes = $derived(
    $running
      ? Math.floor(($now - $running.start_utc_ms) / (MS_PER_SECOND * SECONDS_PER_MINUTE))
      : 0,
  );
</script>

<div class="head">
  <h1 class="h title">Time tracker</h1>
  <div class="lbl">
    This week
    <span class="mono total">{DurationText.hm($weekMinutes + runningMinutes)}</span>
  </div>
</div>
<TimerBar {tracker} {catalog} {ticker} />
<h2 class="h recent">Recent entries</h2>
<div class="list"></div>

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
