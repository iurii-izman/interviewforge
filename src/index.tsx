/* @refresh reload */
import { render } from "solid-js/web";
import App from "./App";
import { initFrontendSentry } from "./sentry";

const root = document.getElementById("root");
if (!root) {
  throw new Error("Root element #root not found");
}

initFrontendSentry();

render(() => <App />, root);
