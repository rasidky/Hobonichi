import { createPinia } from "pinia";
import { createApp } from "vue";
import App from "./App.vue";
import { router } from "./app/router";
import "./styles/main.css";

async function bootstrap() {
  if ("__TAURI_INTERNALS__" in window) {
    try {
      const { restoreStateCurrent, StateFlags } = await import(
        "@tauri-apps/plugin-window-state"
      );
      await restoreStateCurrent(StateFlags.ALL);
    } catch {
      // Browser-only dev (`npm run dev`) — no window-state plugin
    }
  }

  const app = createApp(App);
  app.use(createPinia());
  app.use(router);
  app.mount("#app");
}

void bootstrap();