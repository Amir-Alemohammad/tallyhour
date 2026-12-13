<script lang="ts">
  import { TimeText } from "../services/TimeText";

  let {
    value = $bindable(),
    ariaLabel,
    id,
    width = "84px",
    onchange,
  }: {
    value: string;
    ariaLabel?: string;
    id?: string;
    width?: string;
    onchange?: (value: string) => void;
  } = $props();

  function normalizeOnBlur() {
    value = TimeText.normalize(value);
    onchange?.(value);
  }
</script>

<input
  {id}
  class="mono"
  type="text"
  inputmode="numeric"
  maxlength="5"
  placeholder="09:00"
  aria-label={ariaLabel}
  style:width
  bind:value
  onblur={normalizeOnBlur}
/>

<style>
  input {
    text-align: center;
  }
</style>
