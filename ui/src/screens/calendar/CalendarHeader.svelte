<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Icon from "../../components/Icon.svelte";
  import { CALENDAR_TEXT } from "../../constants/calendar";
  import type { ShiftDirection } from "../../types/reports";

  let {
    label,
    onshift,
    onthisweek,
  }: {
    label: string;
    onshift: (direction: ShiftDirection) => void;
    onthisweek: () => void;
  } = $props();
</script>

<div class="head">
  <h1 class="h">{CALENDAR_TEXT.title}</h1>
  <div class="right">
    <Button
      class="step"
      ariaLabel={CALENDAR_TEXT.previousWeek}
      title={CALENDAR_TEXT.previousWeek}
      onclick={() => onshift(-1)}
    >
      <Icon name="prev" size={16} />
    </Button>
    <Button title={CALENDAR_TEXT.thisWeek} onclick={onthisweek}>{label}</Button>
    <Button
      class="step"
      ariaLabel={CALENDAR_TEXT.nextWeek}
      title={CALENDAR_TEXT.nextWeek}
      onclick={() => onshift(1)}
    >
      <Icon name="next" size={16} />
    </Button>
  </div>
</div>

<style>
  .head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
  }
  .h {
    font-size: 24px;
  }
  .right {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
