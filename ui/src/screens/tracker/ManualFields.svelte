<script lang="ts">
  import Button from "../../components/Button.svelte";
  import DatePicker from "../../components/DatePicker.svelte";
  import TimeField from "../../components/TimeField.svelte";
  import { DurationText } from "../../services/DurationText";
  import { TimeText } from "../../services/TimeText";
  import type { TrackerStore } from "../../stores/TrackerStore";

  let { tracker }: { tracker: TrackerStore } = $props();

  const manual = $derived(tracker.manual);
  const minutes = $derived(TimeText.spanMinutes($manual.from, $manual.to));
</script>

<DatePicker ariaLabel="Date" value={$manual.date} onpick={(date) => tracker.setManual({ date })} />
<TimeField ariaLabel="From" value={$manual.from} onchange={(from) => tracker.setManual({ from })} />
<span class="lbl">to</span>
<TimeField ariaLabel="To" value={$manual.to} onchange={(to) => tracker.setManual({ to })} />
<span class="mono dur">{minutes === null ? "–" : DurationText.hm(minutes)}</span>
<Button variant="primary" onclick={() => void tracker.addManual()}>Add</Button>

<style>
  .dur {
    font-size: 17px;
    font-weight: 600;
    min-width: 52px;
    text-align: right;
  }
</style>
