/* @refresh reload */
import { render } from "solid-js/web";
import App from "./App";
import { initFrontendSentry } from "./sentry";

const root = document.getElementById("root");
if (!root) {
  throw new Error("Root element #root not found");
}

initFrontendSentry();

if (__AUTOMATION_MODE__) {
  document.documentElement.dataset.automationMode = "1";
}

render(() => <App />, root);
