use worker::*;

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    Router::new()
        .get("/health", |_, _| Response::ok("ok"))
        .get("/pq/suite", |_, _| {
            Response::from_json(&serde_json::json!({
                "kem": "X25519 + ML-KEM-768 (HKDF-SHA256 combiner)",
                "signature": "Ed25519 + ML-DSA-65 (both must verify)",
            }))
        })
        .run(req, env)
        .await
}
