<script lang="ts">
  import { untrack } from "svelte";
  import { cue } from "../audio";
  import Field from "../browser/Field.svelte";
  import Keyboard from "../browser/Keyboard.svelte";
  import { erased, line, moved, typed } from "../browser/line";
  import { say } from "../lang";
  import { surface } from "../motion";
  import type { Game } from "../types";

  // Another name for a game, written over the one it has. Once it has one of
  // the user's, the way back to its own is under the field; an empty field is
  // that too.
  interface Props {
    game: Game;
    /** Empty: back to its own. */
    onName: (name: string) => void;
    onClose: () => void;
  }

  let { game, onName, onClose }: Props = $props();

  const own = $derived(game.ownTitle ?? game.title);
  let written = $state(line(untrack(() => game.title)));
  /** Its own name is chosen, under the field. */
  let back = $state(false);

  function write(next: typeof written) {
    written = next;
    back = false;
  }

  function step() {
    if (game.ownTitle === null) return "nothing";
    back = !back;
    return back ? "suggestion" : "nothing";
  }
</script>

<div class="veil" transition:surface={{ by: "0px" }}></div>
<div class="ask" transition:surface={{ by: "3vh" }}>
  <h2>{say.game.rename}</h2>
  <p>{say.game.renameAbout(own)}</p>
  <Field {written} chosen={!back} hint={own} plain />
  {#if game.ownTitle !== null}
    <div class="own framed pane" data-spot="suggestion 0" class:focused={back}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 5v5h5M4.5 10a8 8 0 1 1-.5 4" /></svg>
      {say.game.steamsOwn}
    </div>
  {/if}
</div>

<Keyboard
  enter={say.common.save}
  what={say.game.rename}
  text={written.text}
  suggests={game.ownTitle !== null}
  typist={{
    type: (text) => write(typed(written, text)),
    erase: () => write(erased(written)),
    enter: () => onName(back ? "" : written.text.trim()),
    move: (by) => (written = moved(written, by)),
    step,
    point: () => (back = true),
    close: () => {
      cue("menuClose");
      onClose();
    },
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
    top: 9vh;
    left: 50%;
    width: 116vh;
    margin-left: -58vh;
  }

  h2 {
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  p {
    margin: 1.2vh 0 2.6vh;
    font-size: 2.2vh;
    font-weight: 500;
    line-height: 1.5;
    color: rgb(244 244 245 / 0.78);
  }

  .own {
    display: flex;
    align-items: center;
    gap: 2vh;
    height: 6.6vh;
    margin-top: 0.8vh;
    padding: 0 2.6vh;
    background: rgb(22 27 44 / 0.75);
    font-size: 2.4vh;
    font-weight: 600;
  }

  svg {
    width: 2.8vh;
    height: 2.8vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.4;
  }
</style>
