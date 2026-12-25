<script lang="ts">
  import { say } from "../lib/lang";
  import { tell } from "./line.svelte";

  // Neither avalon nor a game is in front (Steam's store, the desktop).
</script>

<div>
  <p>{say.phone.elsewhere}</p>
  <button class="key full" onclick={() => tell({ do: "home" })}>{say.phone.comeBack}</button>
</div>

<style>
  div {
    display: flex;
    flex: 1;
    flex-direction: column;
    justify-content: center;
    gap: 2rem;
  }

  p {
    font-size: 1.35rem;
    text-align: center;
    text-wrap: balance;
  }
</style>
