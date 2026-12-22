import "./lib/pace";
import { mount } from "svelte";
import App from "./App.svelte";
import Overlay from "./lib/views/Overlay.svelte";
import Film from "./lib/film/Film.svelte";
import Web from "./lib/browser/Web.svelte";
import "@fontsource-variable/montserrat";
import "./app.css";
import { noteFailures } from "./lib/failures";
import { applyMotionTokens } from "./lib/motion";

/** The window this page is in: avalon's own, or its overlay over a game (src-tauri/src/overlay.rs), or the one over web pages (src-tauri/src/browser) or a film (src-tauri/src/film). */
const label: string | undefined = (window as { __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } } })
  .__TAURI_INTERNALS__?.metadata?.currentWindow?.label;

noteFailures();
applyMotionTokens(document.documentElement);
mount(label === "overlay" ? Overlay : label === "browser" ? Web : label === "film" ? Film : App, { target: document.body });
