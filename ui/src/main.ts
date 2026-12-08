import { mount } from "svelte";
import App from "./App.svelte";
import "@fontsource-variable/montserrat";
import "./app.css";
import { applyMotionTokens } from "./lib/motion";

applyMotionTokens(document.documentElement);
mount(App, { target: document.body });
