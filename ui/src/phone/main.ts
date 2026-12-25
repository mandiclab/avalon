// The page a phone opens with the code on the television (src-tauri/src/phone):
// apart from avalon's own windows, with nothing of Tauri in it.

import { mount } from "svelte";
import "@fontsource-variable/montserrat";
import "./phone.css";
import { applyMotionTokens } from "../lib/motion";
import Phone from "./Phone.svelte";

applyMotionTokens(document.documentElement);
mount(Phone, { target: document.body });
