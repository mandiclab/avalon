<script lang="ts">
  // A long row, like a setting: an icon, a name, what is said of it, and a word at its end.
  interface Props {
    icon: string;
    name: string;
    line?: string;
    value?: string;
    focused: boolean;
    /** Can be marked, and whether it is. */
    marked?: boolean;
    /** Not to be had now. */
    dim?: boolean;
  }

  let { icon, name, line, value, marked, focused, dim = false }: Props = $props();
</script>

<div class="row" class:focused class:dim>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={icon} /></svg>
  <div class="words">
    <span class="name">{name}</span>
    {#if line}<span class="line">{line}</span>{/if}
  </div>
  {#if value}<span class="value">{value}</span>{/if}
  {#if marked !== undefined}
    <i class="box" class:marked><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5" /></svg></i>
  {/if}
</div>

<style>
  .row {
    position: relative;
    display: flex;
    align-items: center;
    gap: 2.6vh;
    height: 9.4vh;
    padding: 0 3vh;
    background: rgb(255 255 255 / 0.06);
    transition: transform var(--motion-element) var(--ease-out);
  }

  .row::after {
    content: "";
    position: absolute;
    inset: 0;
    outline: 0.35vh solid var(--accent);
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .focused {
    transform: scale(1.015);
  }

  .focused::after {
    opacity: 1;
  }

  svg {
    flex: none;
    width: 3.8vh;
    height: 3.8vh;
    fill: none;
    stroke: var(--text);
    stroke-width: 1.4;
  }

  .words {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.6vh;
    min-width: 0;
  }

  .name,
  .line {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .name {
    font-size: 2.4vh;
    font-weight: 700;
  }

  .line {
    font-size: 1.9vh;
    font-weight: 500;
    color: rgb(244 244 245 / 0.72);
  }

  .value {
    flex: none;
    font-size: 2vh;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  .box {
    position: relative;
    display: grid;
    flex: none;
    place-items: center;
    width: 3.8vh;
    height: 3.8vh;
    margin-left: 0.6vh;
    border: 0.2vh solid rgb(244 244 245 / 0.45);
  }

  .box::before {
    content: "";
    position: absolute;
    inset: -0.2vh;
    background: var(--text);
  }

  .box::before,
  .box svg {
    opacity: 0;
    transition: opacity var(--motion-micro) var(--ease-out);
  }

  .box svg {
    position: relative;
    width: 3vh;
    height: 3vh;
    stroke: #0a0b12;
    stroke-width: 2.6;
  }

  .box.marked::before,
  .box.marked svg {
    opacity: 1;
  }

  .dim .box {
    opacity: 0.45;
  }

  .dim .words,
  .dim > svg {
    opacity: 0.5;
  }
</style>
