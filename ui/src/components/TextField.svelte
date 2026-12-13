<script lang="ts">
  import { untrack } from "svelte";

  let {
    id,
    label,
    value,
    error = null,
    mono = false,
    inputmode = "text",
    placeholder,
    width,
    labelHidden = false,
    onchange,
  }: {
    id: string;
    label: string;
    value: string;
    error?: string | null;
    mono?: boolean;
    inputmode?: "text" | "numeric" | "decimal";
    placeholder?: string;
    width?: string;
    labelHidden?: boolean;
    onchange: (value: string) => void;
  } = $props();

  let text = $state(untrack(() => value));
  let focused = false;

  // A new value from the parent replaces the local text only while the input is not focused.
  $effect(() => {
    const incoming = value;
    if (!untrack(() => focused)) text = incoming;
  });

  // A value the parent changed while the input had focus (e.g. a normalized one) shows on blur.
  function resync() {
    focused = false;
    text = value;
  }
</script>

<div class="field">
  {#if !labelHidden}
    <label class="lbl" for={id}>{label}</label>
  {/if}
  <input
    {id}
    class:mono
    type="text"
    {inputmode}
    {placeholder}
    aria-label={labelHidden ? label : undefined}
    aria-invalid={error ? "true" : "false"}
    aria-describedby={error ? `${id}-error` : undefined}
    style:width
    bind:value={text}
    onfocus={() => (focused = true)}
    onblur={resync}
    onchange={() => onchange(text)}
  />
  {#if error}
    <span class="err" role="alert" id="{id}-error">{error}</span>
  {/if}
</div>

<style>
  .field {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  input[aria-invalid="true"] {
    border-color: var(--danger);
  }
  .err {
    color: var(--danger);
    font-size: 12px;
  }
</style>
