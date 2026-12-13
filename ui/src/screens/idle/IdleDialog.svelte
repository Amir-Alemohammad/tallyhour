<script lang="ts">
  import Button from "../../components/Button.svelte";
  import Dialog from "../../components/Dialog.svelte";
  import { IDLE_TEXT } from "../../constants/idle";
  import { IdleCopy } from "../../services/IdleCopy";
  import type { IdleStore } from "../../stores/IdleStore";

  let { idle }: { idle: IdleStore } = $props();

  const prompt = $derived(idle.prompt);
</script>

<!-- The mockup's 460px is the content width; a flush card pads its body, so add 2 × 24px. -->
<Dialog
  open={$prompt !== null}
  title={IDLE_TEXT.dialogLabel}
  flush
  maxWidth="508px"
  onclose={() => void idle.resolve("keep")}
>
  {#if $prompt}
    <div class="body">
      <h2 class="h title">{IdleCopy.title($prompt.away_label)}</h2>
      <p class="text">{IdleCopy.body($prompt.since_label, $prompt.project_name)}</p>
      <div class="choices">
        <Button variant="primary" class="choice" onclick={() => void idle.resolve("keep")}>
          {IDLE_TEXT.keep}
        </Button>
        <Button class="choice" onclick={() => void idle.resolve("trim")}>{IDLE_TEXT.trim}</Button>
        <Button class="choice" onclick={() => void idle.resolve("stop")}>{IDLE_TEXT.stop}</Button>
      </div>
    </div>
  {/if}
</Dialog>

<style>
  .body {
    padding: 22px 24px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .title {
    font-size: 20px;
  }
  .text {
    margin: 0;
    color: var(--muted);
  }
  .choices {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .choices :global(.choice) {
    width: 100%;
    justify-content: center;
  }
</style>
