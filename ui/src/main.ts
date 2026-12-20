import "@fontsource/inter/400.css";
import "@fontsource/inter/500.css";
import "@fontsource/inter/600.css";
import "@fontsource/inter/700.css";
import "@fontsource/jetbrains-mono/400.css";
import "@fontsource/jetbrains-mono/600.css";
import "@fontsource/space-grotesk/500.css";
import "@fontsource/space-grotesk/700.css";
import "./styles/tokens.css";
import "./styles/base.css";
import "./styles/controls.css";
import "./styles/interaction.css";
import "./styles/layout.css";
import { mount } from "svelte";
import App from "./App.svelte";

if (import.meta.env.MODE === "mock") (await import("./dev/installMock")).installMock();

mount(App, { target: document.getElementById("app")! });
