import { mount } from "svelte";
import "@fontsource-variable/inter/opsz.css";
import "./app.css";
import App from "./App.svelte";

const target = document.getElementById("app");
if (!target) throw new Error("#app introuvable");

export default mount(App, { target });
