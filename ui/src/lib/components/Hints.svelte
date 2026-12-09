<script lang="ts" module>
  import type { Button } from "./ButtonGlyph.svelte";

  export interface Hint {
    button: Button;
    label: string;
  }
</script>

<script lang="ts">
  import ButtonGlyph from "./ButtonGlyph.svelte";

  let { hints }: { hints: Hint[] } = $props();
</script>

<!-- What each button does right now, with the controller's own buttons. -->
<p class="hints">
  {#each hints as hint (hint.button)}
    <span class="hint"><ButtonGlyph button={hint.button} />{hint.label}</span>
  {/each}
</p>

<style>
  .hints {
    display: flex;
    gap: 2.4vh;
    margin: 0;
    font-size: 1.9vh;
    font-weight: 500;
  }

  .hint {
    display: inline-flex;
    align-items: center;
    gap: 0.6vh;
    white-space: nowrap;
  }
</style>
