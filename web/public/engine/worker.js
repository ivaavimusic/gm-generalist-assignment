// Engine Web Worker. Loads the Rust engine (wasm) once, then answers { id, input } messages.
import init, { analyse_json, engine_version } from "./engine.js";

const ready = init({ module_or_path: new URL("./engine_bg.wasm", import.meta.url) }).then(
  () => self.postMessage({ type: "ready", version: engine_version() }),
  (error) => {
    // tell the page so waiting calls fail instead of hanging
    self.postMessage({ type: "init_error", message: String(error) });
    throw error;
  },
);

self.onmessage = async (event) => {
  const { id, input } = event.data;
  try {
    await ready;
    const t0 = performance.now();
    const result = JSON.parse(analyse_json(JSON.stringify(input)));
    self.postMessage({ id, result, ms: performance.now() - t0 });
  } catch (error) {
    self.postMessage({ id, result: { ok: false, error: { code: "internal", message: String(error) } } });
  }
};
