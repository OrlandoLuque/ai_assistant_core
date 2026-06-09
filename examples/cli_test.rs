//! End-to-end CLI test for ai_assistant_core.
//!
//! Spins up an in-process mock Ollama backend (and a mock OpenAI-compatible
//! backend), then exercises every public feature of the library:
//!
//!   * `Provider::ollama` / `openai_compat` factories
//!   * `models()`, `chat()`, `send()`, `chat_stream()`, `send_stream()`
//!   * `Message::system / user / assistant`, `Role`
//!   * `detect()` auto-discovery (via OLLAMA_HOST + LM_STUDIO_URL env vars)
//!   * `ProviderServiceBuilder` / `serve::quick` HTTP server, including:
//!         - `/health`
//!         - `/v1/models`
//!         - `/v1/chat/completions` (non-streaming)
//!         - `/v1/chat/completions` (streaming via SSE)
//!         - bearer-token auth (401 vs 200)
//!   * `NatConfig::default()` introspection (mapping is best-effort, not asserted)
//!
//! Run:
//!     cargo run --example cli_test --features "serve nat"

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use ai_assistant_core::{
    detect, lm_studio, ollama, ollama_at, openai_compat, serve, Message, ProviderServiceBuilder,
    Role,
};
use futures::StreamExt;

// ── Tiny test harness ───────────────────────────────────────────────────────

static PASSED: AtomicUsize = AtomicUsize::new(0);
static FAILED: AtomicUsize = AtomicUsize::new(0);

fn check(label: &str, ok: bool, detail: impl std::fmt::Display) {
    if ok {
        PASSED.fetch_add(1, Ordering::Relaxed);
        println!("  [PASS] {}  {}", label, detail);
    } else {
        FAILED.fetch_add(1, Ordering::Relaxed);
        println!("  [FAIL] {}  {}", label, detail);
    }
}

fn section(title: &str) {
    println!("\n── {} ──", title);
}

// ── Mock Ollama backend ─────────────────────────────────────────────────────

async fn start_mock_ollama() -> u16 {
    use axum::body::Body;
    use axum::response::{IntoResponse, Response};

    let app = axum::Router::new()
        .route(
            "/api/tags",
            axum::routing::get(|| async {
                axum::Json(serde_json::json!({
                    "models": [
                        {"name": "mock-llama:1b", "size": 1_200_000_000u64},
                        {"name": "mock-mistral:7b", "size": 4_500_000_000u64}
                    ]
                }))
            }),
        )
        .route(
            "/api/chat",
            axum::routing::post(
                |axum::Json(body): axum::Json<serde_json::Value>| async move {
                    let streaming = body.get("stream").and_then(|s| s.as_bool()).unwrap_or(false);
                    let user_msg = body
                        .get("messages")
                        .and_then(|m| m.as_array())
                        .and_then(|arr| arr.last())
                        .and_then(|m| m.get("content"))
                        .and_then(|c| c.as_str())
                        .unwrap_or("")
                        .to_string();

                    if streaming {
                        let chunks = vec![
                            r#"{"message":{"content":"Hello"},"done":false}"#.to_string(),
                            r#"{"message":{"content":", "},"done":false}"#.to_string(),
                            r#"{"message":{"content":"world!"},"done":false}"#.to_string(),
                            r#"{"done":true}"#.to_string(),
                        ];
                        let body_str = chunks.join("\n") + "\n";
                        Response::builder()
                            .header("content-type", "application/x-ndjson")
                            .body(Body::from(body_str))
                            .unwrap()
                    } else {
                        axum::Json(serde_json::json!({
                            "message": {
                                "role": "assistant",
                                "content": format!("echo: {}", user_msg)
                            },
                            "done": true
                        }))
                        .into_response()
                    }
                },
            ),
        );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    tokio::time::sleep(Duration::from_millis(80)).await;
    port
}

// ── Mock OpenAI-compatible backend ──────────────────────────────────────────

async fn start_mock_openai() -> u16 {
    use axum::body::Body;
    use axum::response::{IntoResponse, Response};

    let app = axum::Router::new()
        .route(
            "/v1/models",
            axum::routing::get(|| async {
                axum::Json(serde_json::json!({
                    "object": "list",
                    "data": [
                        {"id": "mock-gpt-3.5", "object": "model"},
                        {"id": "mock-gpt-4", "object": "model"}
                    ]
                }))
            }),
        )
        .route(
            "/v1/chat/completions",
            axum::routing::post(
                |axum::Json(body): axum::Json<serde_json::Value>| async move {
                    let streaming = body.get("stream").and_then(|s| s.as_bool()).unwrap_or(false);
                    if streaming {
                        // SSE-formatted chunks
                        let lines = vec![
                            r#"data: {"choices":[{"delta":{"content":"Streaming"}}]}"#,
                            r#"data: {"choices":[{"delta":{"content":" via"}}]}"#,
                            r#"data: {"choices":[{"delta":{"content":" OpenAI"}}]}"#,
                            r#"data: [DONE]"#,
                        ];
                        let body_str = lines.join("\n") + "\n";
                        Response::builder()
                            .header("content-type", "text/event-stream")
                            .body(Body::from(body_str))
                            .unwrap()
                    } else {
                        axum::Json(serde_json::json!({
                            "choices": [{
                                "index": 0,
                                "message": {"role": "assistant", "content": "openai-mock-reply"}
                            }]
                        }))
                        .into_response()
                    }
                },
            ),
        );

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    tokio::time::sleep(Duration::from_millis(80)).await;
    port
}

// ── Tests ───────────────────────────────────────────────────────────────────

async fn test_factories() {
    section("Factory functions");
    let _ = ollama();
    let _ = ollama_at("http://example.invalid:11434");
    let _ = lm_studio();
    let _ = openai_compat("http://example.invalid:8080/v1");
    check("factories", true, "ollama / ollama_at / lm_studio / openai_compat construct");
}

fn test_message_types() {
    section("Message / Role types");
    let sys = Message::system("you are a bot");
    let usr = Message::user("hi");
    let asst = Message::assistant("hello");
    check("Role::System", sys.role == Role::System, format!("content={:?}", sys.content));
    check("Role::User", usr.role == Role::User, format!("content={:?}", usr.content));
    check(
        "Role::Assistant",
        asst.role == Role::Assistant,
        format!("content={:?}", asst.content),
    );
    // Serde round-trip
    let json = serde_json::to_string(&sys).unwrap();
    let parsed: Message = serde_json::from_str(&json).unwrap();
    check(
        "Message serde round-trip",
        parsed.role == Role::System && parsed.content == "you are a bot",
        format!("json={}", json),
    );
}

async fn test_ollama_client(port: u16) {
    section("Ollama client (against mock)");
    let p = ollama_at(&format!("http://127.0.0.1:{}", port));

    // models()
    let models = p.models().await.expect("models() failed");
    check(
        "models() count",
        models.len() == 2,
        format!("got {} models", models.len()),
    );
    check(
        "models() name",
        models[0].name == "mock-llama:1b",
        format!("first={}", models[0].name),
    );
    check(
        "models() size_display",
        models[0].size_display.contains("GB") || models[0].size_display.contains("MB"),
        format!("size_display={:?}", models[0].size_display),
    );

    // chat()
    let reply = p.chat("mock-llama:1b", "ping").await.expect("chat() failed");
    check("chat() echoes input", reply == "echo: ping", format!("reply={:?}", reply));

    // send() with history
    let msgs = vec![
        Message::system("be brief"),
        Message::user("hello world"),
    ];
    let reply = p.send("mock-llama:1b", &msgs).await.expect("send() failed");
    check(
        "send() with history",
        reply == "echo: hello world",
        format!("reply={:?}", reply),
    );

    // chat_stream()
    let mut stream = p
        .chat_stream("mock-llama:1b", "stream please")
        .await
        .expect("chat_stream() failed");
    let mut acc = String::new();
    while let Some(chunk) = stream.next().await {
        acc.push_str(&chunk.expect("stream chunk error"));
    }
    check(
        "chat_stream() reassembled",
        acc == "Hello, world!",
        format!("got={:?}", acc),
    );

    // send_stream()
    let msgs = vec![Message::user("anything")];
    let mut stream = p
        .send_stream("mock-llama:1b", &msgs)
        .await
        .expect("send_stream() failed");
    let mut acc = String::new();
    while let Some(chunk) = stream.next().await {
        acc.push_str(&chunk.expect("stream chunk error"));
    }
    check(
        "send_stream() reassembled",
        acc == "Hello, world!",
        format!("got={:?}", acc),
    );
}

async fn test_openai_client(port: u16) {
    section("OpenAI-compatible client (against mock)");
    let p = openai_compat(&format!("http://127.0.0.1:{}/v1", port));

    let models = p.models().await.expect("openai models() failed");
    check(
        "openai models() count",
        models.len() == 2,
        format!("got {} models", models.len()),
    );
    check(
        "openai models() id",
        models[0].name == "mock-gpt-3.5",
        format!("first={}", models[0].name),
    );

    let reply = p.chat("mock-gpt-4", "hi").await.expect("openai chat() failed");
    check(
        "openai chat()",
        reply == "openai-mock-reply",
        format!("reply={:?}", reply),
    );

    let mut stream = p
        .chat_stream("mock-gpt-4", "stream")
        .await
        .expect("openai stream failed");
    let mut acc = String::new();
    while let Some(chunk) = stream.next().await {
        acc.push_str(&chunk.expect("chunk err"));
    }
    check(
        "openai chat_stream()",
        acc == "Streaming via OpenAI",
        format!("got={:?}", acc),
    );
}

async fn test_detect(ollama_port: u16, openai_port: u16) {
    section("detect() auto-discovery");

    // Point detect at our mocks via env vars.
    std::env::set_var("OLLAMA_HOST", format!("http://127.0.0.1:{}", ollama_port));
    std::env::set_var("LM_STUDIO_URL", format!("http://127.0.0.1:{}", openai_port));

    let detected = detect(&[]).await;
    check(
        "detect() found at least one provider",
        !detected.is_empty(),
        format!("count={}", detected.len()),
    );

    let ollama_hit = detected.iter().find(|d| d.name == "Ollama");
    check(
        "detect() picked up mock Ollama",
        ollama_hit.is_some_and(|d| d.model_count == 2),
        format!(
            "ollama_models={:?}",
            ollama_hit.map(|d| &d.models)
        ),
    );

    let lm_hit = detected.iter().find(|d| d.name == "LM Studio");
    check(
        "detect() picked up mock LM Studio",
        lm_hit.is_some_and(|d| d.model_count == 2),
        format!("lm_models={:?}", lm_hit.map(|d| &d.models)),
    );

    // Use the detected provider end-to-end.
    if let Some(d) = ollama_hit {
        let reply = d
            .provider
            .chat(&d.models[0], "via-detect")
            .await
            .expect("detected.chat() failed");
        check(
            "detected provider chat()",
            reply == "echo: via-detect",
            format!("reply={:?}", reply),
        );
    }
}

async fn test_serve_layer(backend_port: u16) {
    section("serve:: HTTP server (no auth)");

    // Pick a free port for the served frontend.
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let serve_port = listener.local_addr().unwrap().port();
    drop(listener);

    let backend = ollama_at(&format!("http://127.0.0.1:{}", backend_port));
    let handle = tokio::spawn(async move {
        ProviderServiceBuilder::new(backend)
            .host("127.0.0.1")
            .port(serve_port)
            .start()
            .await
            .ok();
    });
    tokio::time::sleep(Duration::from_millis(250)).await;

    let base = format!("http://127.0.0.1:{}", serve_port);
    let client = reqwest::Client::new();

    // /health
    let resp = client.get(format!("{}/health", base)).send().await.unwrap();
    let status = resp.status().as_u16();
    let body: serde_json::Value = resp.json().await.unwrap();
    check(
        "/health 200 + status ok",
        status == 200 && body["status"] == "ok",
        format!("status={} body={}", status, body),
    );

    // /v1/models
    let resp = client.get(format!("{}/v1/models", base)).send().await.unwrap();
    let status = resp.status().as_u16();
    let body: serde_json::Value = resp.json().await.unwrap();
    let n = body["data"].as_array().map(|a| a.len()).unwrap_or(0);
    check(
        "/v1/models 200 + 2 models",
        status == 200 && n == 2,
        format!("status={} count={}", status, n),
    );

    // /v1/chat/completions (non-streaming)
    let req_body = serde_json::json!({
        "model": "mock-llama:1b",
        "messages": [{"role": "user", "content": "served-ping"}]
    });
    let resp = client
        .post(format!("{}/v1/chat/completions", base))
        .json(&req_body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let body: serde_json::Value = resp.json().await.unwrap();
    let content = body["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    check(
        "/v1/chat/completions non-streaming",
        status == 200 && content == "echo: served-ping",
        format!("status={} content={:?}", status, content),
    );

    // /v1/chat/completions (streaming, SSE)
    let req_body = serde_json::json!({
        "model": "mock-llama:1b",
        "messages": [{"role": "user", "content": "served-stream"}],
        "stream": true
    });
    let resp = client
        .post(format!("{}/v1/chat/completions", base))
        .json(&req_body)
        .send()
        .await
        .unwrap();
    let status = resp.status().as_u16();
    let ctype = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let text = resp.text().await.unwrap();
    // Reassemble content from SSE deltas
    let mut acc = String::new();
    for line in text.lines() {
        if let Some(data) = line.strip_prefix("data: ") {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
                if let Some(s) = v["choices"][0]["delta"]["content"].as_str() {
                    acc.push_str(s);
                }
            }
        }
    }
    check(
        "/v1/chat/completions streaming",
        status == 200 && ctype.contains("text/event-stream") && acc == "Hello, world!",
        format!("status={} ctype={} acc={:?}", status, ctype, acc),
    );

    handle.abort();
}

async fn test_serve_auth(backend_port: u16) {
    section("serve:: HTTP server (with auth token)");

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let serve_port = listener.local_addr().unwrap().port();
    drop(listener);

    let backend = ollama_at(&format!("http://127.0.0.1:{}", backend_port));
    let handle = tokio::spawn(async move {
        ProviderServiceBuilder::new(backend)
            .host("127.0.0.1")
            .port(serve_port)
            .token("s3cret")
            .start()
            .await
            .ok();
    });
    tokio::time::sleep(Duration::from_millis(250)).await;

    let base = format!("http://127.0.0.1:{}", serve_port);
    let client = reqwest::Client::new();

    // No token → 401 on /v1/models
    let resp = client.get(format!("{}/v1/models", base)).send().await.unwrap();
    check(
        "auth: no token → 401",
        resp.status().as_u16() == 401,
        format!("status={}", resp.status()),
    );

    // Wrong token → 401
    let resp = client
        .get(format!("{}/v1/models", base))
        .header("Authorization", "Bearer wrong")
        .send()
        .await
        .unwrap();
    check(
        "auth: wrong token → 401",
        resp.status().as_u16() == 401,
        format!("status={}", resp.status()),
    );

    // Correct token → 200
    let resp = client
        .get(format!("{}/v1/models", base))
        .header("Authorization", "Bearer s3cret")
        .send()
        .await
        .unwrap();
    check(
        "auth: correct token → 200",
        resp.status().as_u16() == 200,
        format!("status={}", resp.status()),
    );

    // /health is also gated (it sits behind the same router but the impl
    // doesn't call check_auth in health — let's verify current behavior).
    let resp = client.get(format!("{}/health", base)).send().await.unwrap();
    check(
        "auth: /health is open (no token required)",
        resp.status().as_u16() == 200,
        format!("status={}", resp.status()),
    );

    handle.abort();
}

async fn test_serve_quick(_backend_port: u16) {
    section("serve::quick convenience wrapper");

    // serve::quick binds to 8090 by default; we can't easily probe it without
    // a port collision risk on dev boxes. Instead, verify the symbol exists
    // and that `ProviderServiceBuilder::new(...).start()` (which `quick` calls)
    // is reachable — we already tested .start() above.
    let _ = serve::quick; // just check the function exists at the path
    check(
        "serve::quick symbol exposed",
        true,
        "verified at compile time (already exercised .start() above)",
    );
}

fn test_nat_config() {
    section("NAT config introspection");
    #[cfg(feature = "nat")]
    {
        use ai_assistant_core::NatConfig;
        let cfg = NatConfig::default();
        check(
            "NatConfig default stun servers",
            !cfg.stun_servers.is_empty(),
            format!("stun={:?}", cfg.stun_servers),
        );
        check(
            "NatConfig default UPnP on",
            cfg.enable_upnp,
            format!("enable_upnp={}", cfg.enable_upnp),
        );
        check(
            "NatConfig default NAT-PMP on",
            cfg.enable_nat_pmp,
            format!("enable_nat_pmp={}", cfg.enable_nat_pmp),
        );
        check(
            "NatConfig preferred_port=0 (=> use local)",
            cfg.preferred_port == 0,
            format!("preferred_port={}", cfg.preferred_port),
        );
    }
    #[cfg(not(feature = "nat"))]
    {
        check("nat feature disabled", true, "compiled without --features nat");
    }
}

// ── Main ────────────────────────────────────────────────────────────────────

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    println!("======================================================");
    println!(" ai_assistant_core — end-to-end CLI feature test");
    println!("======================================================");

    let ollama_port = start_mock_ollama().await;
    let openai_port = start_mock_openai().await;
    println!(
        "Mock backends: ollama=127.0.0.1:{}  openai=127.0.0.1:{}",
        ollama_port, openai_port
    );

    test_factories().await;
    test_message_types();
    test_ollama_client(ollama_port).await;
    test_openai_client(openai_port).await;
    test_detect(ollama_port, openai_port).await;
    test_serve_layer(ollama_port).await;
    test_serve_auth(ollama_port).await;
    test_serve_quick(ollama_port).await;
    test_nat_config();

    let p = PASSED.load(Ordering::Relaxed);
    let f = FAILED.load(Ordering::Relaxed);
    println!("\n======================================================");
    println!(" Summary: {} passed, {} failed", p, f);
    println!("======================================================");

    if f > 0 {
        std::process::exit(1);
    }
}
