import { mount } from "svelte";
import "@fontsource-variable/inter/opsz.css";
import "./app.css";
import App from "./App.svelte";
import { applyTheme, savedTheme } from "./lib/theme";

// Avant le premier rendu : pas d'éclair clair quand le sombre est imposé.
applyTheme(savedTheme());

const target = document.getElementById("app");
if (!target) throw new Error("#app introuvable");

export default mount(App, { target });
