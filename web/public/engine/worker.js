// Engine Web Worker. Loads the Rust engine (wasm) once, then answers { id, input, op } messages.
// op "analyse" (default) runs analyse_json, "designs" runs designs_json, "live" finds the roads and
// zone of the plot and runs the analysis in one call (live_json), "site" runs the lookup alone
// (with input.repeat, that many times, for timing).
import init, { analyse_json, designs_json, engine_version, live_json, site_init, site_json } from "./engine.js";

// the full BMA extract: the map's .min files drop the road names and the width fields
const ROADS = "/data/thonglor/roads.geojson";
const ZONES = "/data/thonglor/zones.geojson";

const wasm = init({ module_or_path: new URL("./engine_bg.wasm", import.meta.url) });

const ready = wasm.then(
  () => self.postMessage({ type: "ready", version: engine_version() }),
  (error) => {
    // tell the page so waiting calls fail instead of hanging
    self.postMessage({ type: "init_error", message: String(error) });
    throw error;
  },
);

// roads and zones load beside the wasm; without them "live" still runs (no roads, fallback zone)
const text = (url) => fetch(url).then((r) => (r.ok ? r.text() : Promise.reject(new Error(`${url} ${r.status}`))));
const siteReady = Promise.all([wasm, text(ROADS), text(ZONES)])
  .then(([, roads, zones]) => {
    const t0 = performance.now();
    const r = JSON.parse(site_init(roads, zones));
    self.postMessage({ type: "site_ready", ...r, ms: performance.now() - t0 });
  })
  .catch((error) => self.postMessage({ type: "site_error", message: String(error) }));

const OPS = { analyse: analyse_json, designs: designs_json, live: live_json };

self.onmessage = async (event) => {
  const { id, input, op } = event.data;
  try {
    await ready;
    if (op === "live" || op === "site") await siteReady;
    const t0 = performance.now();
    let result;
    if (op === "site") {
      const plot = JSON.stringify(input.plot);
      const n = Math.max(1, input.repeat ?? 1);
      for (let i = 0; i < n; i++) result = site_json(plot);
      result = JSON.parse(result);
      self.postMessage({ id, result, ms: (performance.now() - t0) / n });
      return;
    }
    result = JSON.parse((OPS[op] ?? analyse_json)(JSON.stringify(input)));
    self.postMessage({ id, result, ms: performance.now() - t0 });
  } catch (error) {
    self.postMessage({ id, result: { ok: false, error: { code: "internal", message: String(error) } } });
  }
};
