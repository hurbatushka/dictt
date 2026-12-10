import "./app/globals";
import "./vendor/direcby/tokens.css";
import "./vendor/direcby/bundle.css";
import "./vendor/direcby/bundle.js";
import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import "./app/app.css";
import "./app/light.css";

const el = document.getElementById("root");
if (el) createRoot(el).render(<App />);
