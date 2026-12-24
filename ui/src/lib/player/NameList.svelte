<script lang="ts">
  import { cue } from "../audio";
  import Field from "../browser/Field.svelte";
  import Keyboard from "../browser/Keyboard.svelte";
  import { erased, line, moved, typed } from "../browser/line";
  import { say } from "../lang";
  import { surface } from "../motion";

  // What a playlist is called: written over what is offered.
  interface Props {
    name: string;
    onName: (name: string) => void;
    onClose: () => void;
  }

  let { name, onName, onClose }: Props = $props();

  // svelte-ignore state_referenced_locally
  let written = $state(line(name));
</script>

<div class="veil" transition:surface={{ by: "0px" }}></div>
<div class="ask" transition:surface={{ by: "3vh" }}>
  <h2>{say.player.nameIt}</h2>
  <Field {written} chosen hint={say.player.nameIt} />
</div>

<Keyboard
  enter={say.common.save}
  typist={{
    type: (text) => (written = typed(written, text)),
    erase: () => (written = erased(written)),
    enter: () => (written.text.trim() ? onName(written.text.trim()) : cue("bump")),
    move: (by) => (written = moved(written, by)),
    step: () => "nothing",
    close: onClose,
  }}
/>

<style>
  .veil {
    position: fixed;
    z-index: 2;
    inset: 0;
    background: rgb(3 5 11 / 0.94);
  }

  .ask {
    position: fixed;
    z-index: 2;
    top: 14vh;
    left: 50%;
    width: 116vh;
    margin-left: -58vh;
  }

  h2 {
    margin: 0 0 2.6vh;
    font-size: 3.4vh;
    font-weight: 600;
  }
</style>
