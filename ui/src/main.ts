import { mount } from "svelte";
import App from "./App.svelte";
import Overlay from "./lib/views/Overlay.svelte";
import Web from "./lib/browser/Web.svelte";
import "@fontsource-variable/montserrat";
import "./app.css";
import { applyMotionTokens } from "./lib/motion";

/** The window this page is in: avalon's own, or its overlay over a game (src-tauri/src/overlay.rs), or the one over web pages (src-tauri/src/browser). */
const label: string | undefined = (window as { __TAURI_INTERNALS__?: { metadata?: { currentWindow?: { label?: string } } } })
  .__TAURI_INTERNALS__?.metadata?.currentWindow?.label;

applyMotionTokens(document.documentElement);
mount(label === "overlay" ? Overlay : label === "browser" ? Web : App, { target: document.body });
