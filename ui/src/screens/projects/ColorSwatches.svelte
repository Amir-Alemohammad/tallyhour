<script lang="ts">
  let {
    colors,
    value,
    onpick,
  }: { colors: string[]; value: string; onpick: (color: string) => void } = $props();
</script>

<div class="swatches">
  {#each colors as color (color)}
    {@const selected = color === value}
    <button
      type="button"
      class="swatch"
      aria-label="Color {color}"
      title="Color {color}"
      aria-pressed={selected}
      style:background={color}
      style:box-shadow={selected ? `0 0 0 3px var(--panel), 0 0 0 5px ${color}` : "none"}
      onclick={() => onpick(color)}
    ></button>
  {/each}
</div>

<style>
  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .swatch {
    width: 32px;
    height: 32px;
    border-radius: 50%;
    border: none;
    padding: 0;
    cursor: pointer;
  }
  .swatch:hover {
    transform: scale(1.15);
  }
</style>
