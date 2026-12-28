import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app";
import { start } from "./session";

// With Back, a browser may show the page as it was left. Somebody may have signed out since.
window.addEventListener("pageshow", (event) => event.persisted && window.location.reload());

const session = await start();
createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <App start={session} />
  </StrictMode>,
);
