<script lang="ts">
  import { cue } from "../audio";
  import { imageSources } from "../api";
  import FallbackImage from "../components/FallbackImage.svelte";
  import Hints from "../components/Hints.svelte";
  import PlaceIcon from "../components/PlaceIcon.svelte";
  import { doing, friends, online, refreshFriends } from "../friends.svelte";
  import { onAction, type Action } from "../input";

  // The Steam friends: in a game first, then online, then the rest, one row
  // each like Settings' rows: their picture, their name and what they are up
  // to. Up/down go through them; B leaves. No chat: that stays in Steam.
  let { onBack }: { onBack: () => void } = $props();

  let index = $state(0);
  const list = $derived(friends.list ?? []);
  const summary = $derived.by(() => {
    const on = online(list).length;
    const playing = list.filter((friend) => friend.playing).length;
    return `${on} online${playing ? ` · ${playing} in a game` : ""}`;
  });

  refreshFriends();

  $effect(() => onAction(handle));

  function handle(action: Action) {
    switch (action) {
      case "up":
      case "down": {
        const next = Math.min(Math.max(index + (action === "up" ? -1 : 1), 0), list.length - 1);
        if (next === index || list.length === 0) return cue("bump");
        index = next;
        cue("move");
        break;
      }
      case "back":
        onBack();
        break;
      default:
        cue("bump");
    }
  }
</script>

<header>
  <div>
    <h1><span class="symbol"><PlaceIcon place="friends" /></span>Friends</h1>
    {#if friends.list}<p class="summary">{summary}</p>{/if}
  </div>
  <Hints hints={[{ button: "back", label: "Back" }]} />
</header>

<main class="friends">
  {#if friends.list === null}
    <p class="note">{friends.error ?? "Asking Steam…"}</p>
  {:else if list.length === 0}
    <p class="note">No friends on Steam yet</p>
  {:else}
    <ul class="rows" style:--index={index}>
      {#each list as friend, i (friend.steamId)}
        <li class="row" class:focused={index === i} class:offline={friend.status === "offline"}>
          <div class="plate"></div>
          <div class="avatar">
            <FallbackImage sources={imageSources(friend.avatar ? [friend.avatar] : [])} alt="">
              {#snippet fallback()}
                <span class="initial">{friend.name.charAt(0).toUpperCase()}</span>
              {/snippet}
            </FallbackImage>
          </div>
          <div class="text">
            <span class="name">{friend.name}</span>
            <span class="doing" class:playing={friend.playing}>{doing(friend)}</span>
          </div>
        </li>
      {/each}
    </ul>
  {/if}
</main>

<style>
  header {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    z-index: 2;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    padding: 6vh var(--edge) 0;
  }

  h1 {
    display: flex;
    align-items: center;
    gap: 1.4vh;
    margin: 0;
    font-size: 3.4vh;
    font-weight: 600;
  }

  .symbol {
    --stroke: 1.5;
    width: 3.6vh;
    height: 3.6vh;
  }

  .summary {
    margin: 1vh 0 0 5vh;
    font-size: 1.8vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .friends {
    position: fixed;
    inset: 0;
    padding: 17vh var(--edge) 0;
    overflow: hidden;
    mask-image: linear-gradient(transparent 14vh, #000 18vh);
  }

  .note {
    margin: 2vh 0 0;
    font-size: 2.2vh;
    font-weight: 500;
    color: var(--text-dim);
  }

  .rows {
    display: flex;
    flex-direction: column;
    gap: 1.6vh;
    max-width: 90vh;
    margin: 0;
    padding: 1vh 0;
    list-style: none;
    /* The list slides so the focused row stays in view past the sixth. */
    transform: translateY(calc(max(var(--index) - 5, 0) * -11.6vh));
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.4vh;
    height: 10vh;
    padding: 0 2.4vh;
    will-change: transform;
    transition:
      transform var(--motion-element) var(--ease-out),
      opacity var(--motion-micro) var(--ease-out);
  }

  .row.offline {
    opacity: 0.55;
  }

  .row.focused {
    z-index: 1;
    opacity: 1;
    transform: scale(1.025);
  }

  .plate {
    position: absolute;
    inset: 0;
    background: rgb(255 255 255 / 0.06);
    outline: 0.35vh solid transparent;
    transition: outline-color var(--motion-micro) var(--ease-out);
  }

  .focused .plate {
    outline-color: var(--accent);
  }

  .avatar {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    width: 6.4vh;
    height: 6.4vh;
    overflow: hidden;
    background: rgb(255 255 255 / 0.1);
  }

  .initial {
    font-size: 2.8vh;
    font-weight: 700;
  }

  .text {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 0.6vh;
    min-width: 0;
  }

  .name {
    font-size: 2.4vh;
    font-weight: 700;
  }

  .doing {
    font-size: 1.7vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.75);
  }

  .doing.playing {
    color: var(--text);
    font-weight: 600;
  }
</style>
