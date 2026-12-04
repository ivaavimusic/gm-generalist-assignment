// Engine Web Worker. Loads the Rust engine (wasm) once, then answers { id, input, op } messages.
// op "analyse" (default) runs analyse_json, op "designs" runs designs_json.
import init, { analyse_json, designs_json, engine_version } from "./engine.js";

const ready = init({ module_or_path: new URL("./engine_bg.wasm", import.meta.url) }).then(
  () => self.postMessage({ type: "ready", version: engine_version() }),
  (error) => {
    // tell the page so waiting calls fail instead of hanging
    self.postMessage({ type: "init_error", message: String(error) });
    throw error;
  },
);

self.onmessage = async (event) => {
  const { id, input, op } = event.data;
  try {
    await ready;
    const t0 = performance.now();
    const run = op === "designs" ? designs_json : analyse_json;
    const result = JSON.parse(run(JSON.stringify(input)));
    self.postMessage({ id, result, ms: performance.now() - t0 });
  } catch (error) {
    self.postMessage({ id, result: { ok: false, error: { code: "internal", message: String(error) } } });
  }
};
