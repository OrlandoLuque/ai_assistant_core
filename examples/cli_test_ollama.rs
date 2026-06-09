//! End-to-end CLI test against a **real local Ollama** instance.
//!
//! Auto-detects Ollama, picks the smallest available model (override with
//! `--model <name>`), then exercises every public feature of the library:
//!
//!   * `detect()` / `Provider::models()`
//!   * `chat()`, `send()` (with system + user history)
//!   * `chat_stream()`, `send_stream()` — streamed live to stdout
//!   * `ProviderServiceBuilder` HTTP server (random local port) — hit it
//!     with `reqwest` for `/health`, `/v1/models`, `/v1/chat/completions`
//!     in non-streaming and streaming SSE modes, with and without a bearer
//!     token.
//!   * `NatConfig::default()` introspection (mapping result printed best-effort)
//!
//! Run:
//!     cargo run --example cli_test_ollama --features "serve nat"
//!     cargo run --example cli_test_ollama --features "serve nat" -- --model llama3.1:8b
//!     cargo run --example cli_test_ollama --features "serve nat" -- --url http://other:11434

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use ai_assistant_core::{
    detect, ollama, ollama_at, Message, NatConfig, ProviderServiceBuilder, Role,
};
use futures::StreamExt;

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

fn arg(args: &[String], flag: &str) -> Option<String> {
    args.iter().position(|a| a == flag).and_then(|i| args.get(i + 1)).cloned()
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    println!("======================================================");
    println!(" ai_assistant_core — end-to-end test against real Ollama");
    println!("======================================================");

    let args: Vec<String> = std::env::args().collect();
    let url_override = arg(&args, "--url");
    let model_override = arg(&args, "--model");

    // ── 1. detect() ────────────────────────────────────────────────────────
    section("detect() against the real machine");
    if let Some(ref u) = url_override {
        std::env::set_var("OLLAMA_HOST", u);
    }
    let detected = detect(&[]).await;
    let ollama_hit = detected.iter().find(|d| d.name == "Ollama");
    check(
        "detect() found Ollama",
        ollama_hit.is_some(),
        match ollama_hit {
            Some(d) => format!("at {} with {} models", d.url, d.model_count),
            None => "not found — is `ollama serve` running?".to_string(),
        },
    );
    if ollama_hit.is_none() {
        finish();
        return;
    }
    let detected_url = ollama_hit.unwrap().url.clone();

    // ── 2. Provider construction ───────────────────────────────────────────
    section("Provider construction");
    let provider = if let Some(u) = url_override {
        ollama_at(&u)
    } else if detected_url != "http://localhost:11434" {
        ollama_at(&detected_url)
    } else {
        ollama()
    };
    check("ollama() / ollama_at() constructs", true, format!("url={}", detected_url));

    // ── 3. models() ────────────────────────────────────────────────────────
    section("models()");
    let models = match provider.models().await {
        Ok(m) => m,
        Err(e) => {
            check("models() succeeded", false, format!("error: {}", e));
            finish();
            return;
        }
    };
    check("models() non-empty", !models.is_empty(), format!("{} models", models.len()));
    for m in &models {
        println!("    · {:<40} {}", m.name, m.size_display);
    }

    // Pick the smallest model (fastest first response) unless user overrides.
    let chosen = if let Some(name) = model_override {
        match models.iter().find(|m| m.name == name) {
            Some(m) => m.clone(),
            None => {
                check("requested --model exists", false, format!("not found: {}", name));
                finish();
                return;
            }
        }
    } else {
        // Prefer instruction/chat-tuned models — base models will often
        // return `done:true` immediately when given a system message.
        let is_base = |n: &str| {
            let n = n.to_lowercase();
            n.contains(":base") || n.ends_with("-base") || n.contains("-base-")
        };
        let mut candidates: Vec<_> =
            models.iter().filter(|m| !is_base(&m.name)).cloned().collect();
        if candidates.is_empty() {
            candidates = models.clone();
        }
        candidates.sort_by_key(|m| m.size.unwrap_or(u64::MAX));
        candidates.into_iter().next().unwrap()
    };
    println!("    → using model: {} ({})", chosen.name, chosen.size_display);
    let model = chosen.name.as_str();

    // ── 4. chat() ──────────────────────────────────────────────────────────
    section("chat() — one-shot prompt");
    let t = Instant::now();
    match provider.chat(model, "Reply with exactly: OK").await {
        Ok(reply) => {
            let preview = reply.chars().take(80).collect::<String>();
            check(
                "chat() returned non-empty reply",
                !reply.trim().is_empty(),
                format!("({:.1}s) {:?}", t.elapsed().as_secs_f32(), preview),
            );
        }
        Err(e) => check("chat() returned non-empty reply", false, format!("error: {}", e)),
    }

    // ── 5. send() with history ─────────────────────────────────────────────
    section("send() — system + user history");
    let msgs = vec![
        Message::system("You answer in a single short sentence."),
        Message::user("What colour is the sky on a clear day?"),
    ];
    let t = Instant::now();
    match provider.send(model, &msgs).await {
        Ok(reply) => {
            let preview = reply.chars().take(80).collect::<String>();
            check(
                "send() returned non-empty reply",
                !reply.trim().is_empty(),
                format!("({:.1}s) {:?}", t.elapsed().as_secs_f32(), preview),
            );
        }
        Err(e) => check("send() returned non-empty reply", false, format!("error: {}", e)),
    }
    // Check Role variants compile & equal as expected (cheap, no-network)
    check(
        "Role variants",
        msgs[0].role == Role::System && msgs[1].role == Role::User,
        "System/User",
    );

    // ── 6. chat_stream() ───────────────────────────────────────────────────
    section("chat_stream() — live token stream");
    print!("    stream: ");
    let t = Instant::now();
    let mut chunk_count = 0usize;
    let mut acc = String::new();
    match provider.chat_stream(model, "Reply with exactly: ABC").await {
        Ok(mut stream) => {
            while let Some(c) = stream.next().await {
                match c {
                    Ok(s) => {
                        print!("{}", s);
                        use std::io::Write;
                        let _ = std::io::stdout().flush();
                        acc.push_str(&s);
                        chunk_count += 1;
                    }
                    Err(e) => {
                        println!("\n    stream error: {}", e);
                        break;
                    }
                }
            }
            println!();
            check(
                "chat_stream() yielded chunks",
                chunk_count > 0 && !acc.trim().is_empty(),
                format!(
                    "({:.1}s) {} chunks, {} chars",
                    t.elapsed().as_secs_f32(),
                    chunk_count,
                    acc.len()
                ),
            );
        }
        Err(e) => check("chat_stream() started", false, format!("error: {}", e)),
    }

    // ── 7. send_stream() ───────────────────────────────────────────────────
    section("send_stream() — streamed conversation");
    let msgs = vec![
        Message::system("You answer in 5 words or less."),
        Message::user("Name one programming language."),
    ];
    print!("    stream: ");
    let t = Instant::now();
    let mut chunk_count = 0usize;
    let mut acc = String::new();
    match provider.send_stream(model, &msgs).await {
        Ok(mut stream) => {
            while let Some(c) = stream.next().await {
                match c {
                    Ok(s) => {
                        print!("{}", s);
                        use std::io::Write;
                        let _ = std::io::stdout().flush();
                        acc.push_str(&s);
                        chunk_count += 1;
                    }
                    Err(e) => {
                        println!("\n    stream error: {}", e);
                        break;
                    }
                }
            }
            println!();
            check(
                "send_stream() yielded chunks",
                chunk_count > 0 && !acc.trim().is_empty(),
                format!(
                    "({:.1}s) {} chunks, {} chars",
                    t.elapsed().as_secs_f32(),
                    chunk_count,
                    acc.len()
                ),
            );
        }
        Err(e) => check("send_stream() started", false, format!("error: {}", e)),
    }

    // ── 8. serve:: HTTP server (no auth) ───────────────────────────────────
    section("serve:: HTTP server (no auth) → backed by real Ollama");
    let serve_port = pick_free_port().await;
    let backend = ollama_at(&detected_url);
    let handle = tokio::spawn(async move {
        ProviderServiceBuilder::new(backend)
            .host("127.0.0.1")
            .port(serve_port)
            .start()
            .await
            .ok();
    });
    tokio::time::sleep(Duration::from_millis(400)).await;

    let base = format!("http://127.0.0.1:{}", serve_port);
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .unwrap();

    // /health
    let resp = client.get(format!("{}/health", base)).send().await.unwrap();
    let st = resp.status().as_u16();
    let body: serde_json::Value = resp.json().await.unwrap();
    check(
        "/health",
        st == 200 && body["status"] == "ok",
        format!("status={} body={}", st, body),
    );

    // /v1/models
    let resp = client.get(format!("{}/v1/models", base)).send().await.unwrap();
    let st = resp.status().as_u16();
    let body: serde_json::Value = resp.json().await.unwrap();
    let n = body["data"].as_array().map(|a| a.len()).unwrap_or(0);
    check(
        "/v1/models",
        st == 200 && n > 0,
        format!("status={} count={}", st, n),
    );

    // /v1/chat/completions (non-streaming)
    let req_body = serde_json::json!({
        "model": model,
        "messages": [{"role": "user", "content": "Reply with exactly: OK"}]
    });
    let t = Instant::now();
    let resp = client
        .post(format!("{}/v1/chat/completions", base))
        .json(&req_body)
        .send()
        .await
        .unwrap();
    let st = resp.status().as_u16();
    let body: serde_json::Value = resp.json().await.unwrap();
    let content = body["choices"][0]["message"]["content"]
        .as_str()
        .unwrap_or("")
        .to_string();
    check(
        "/v1/chat/completions (non-streaming)",
        st == 200 && !content.trim().is_empty(),
        format!(
            "({:.1}s) status={} content={:?}",
            t.elapsed().as_secs_f32(),
            st,
            content.chars().take(60).collect::<String>()
        ),
    );

    // /v1/chat/completions (streaming SSE)
    let req_body = serde_json::json!({
        "model": model,
        "messages": [{"role": "user", "content": "Reply with exactly: XYZ"}],
        "stream": true
    });
    let t = Instant::now();
    let resp = client
        .post(format!("{}/v1/chat/completions", base))
        .json(&req_body)
        .send()
        .await
        .unwrap();
    let st = resp.status().as_u16();
    let ctype = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    print!("    sse:    ");
    let mut byte_stream = resp.bytes_stream();
    let mut buffer = String::new();
    let mut sse_acc = String::new();
    let mut sse_chunks = 0usize;
    while let Some(b) = byte_stream.next().await {
        match b {
            Ok(bytes) => {
                buffer.push_str(&String::from_utf8_lossy(&bytes));
                while let Some(pos) = buffer.find('\n') {
                    let line = buffer[..pos].to_string();
                    buffer = buffer[pos + 1..].to_string();
                    let line = line.trim();
                    if let Some(data) = line.strip_prefix("data: ") {
                        if data == "[DONE]" {
                            continue;
                        }
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(data) {
                            if let Some(s) = v["choices"][0]["delta"]["content"].as_str() {
                                print!("{}", s);
                                use std::io::Write;
                                let _ = std::io::stdout().flush();
                                sse_acc.push_str(s);
                                sse_chunks += 1;
                            }
                        }
                    }
                }
            }
            Err(_) => break,
        }
    }
    println!();
    check(
        "/v1/chat/completions (SSE streaming)",
        st == 200 && ctype.contains("text/event-stream") && sse_chunks > 0,
        format!(
            "({:.1}s) status={} ctype={} {} chunks {} chars",
            t.elapsed().as_secs_f32(),
            st,
            ctype,
            sse_chunks,
            sse_acc.len()
        ),
    );

    handle.abort();

    // ── 9. serve:: HTTP server (with auth token) ──────────────────────────
    section("serve:: HTTP server (bearer token)");
    let serve_port = pick_free_port().await;
    let backend = ollama_at(&detected_url);
    let handle = tokio::spawn(async move {
        ProviderServiceBuilder::new(backend)
            .host("127.0.0.1")
            .port(serve_port)
            .token("s3cret")
            .start()
            .await
            .ok();
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    let base = format!("http://127.0.0.1:{}", serve_port);
    let client = reqwest::Client::new();

    let resp = client.get(format!("{}/v1/models", base)).send().await.unwrap();
    check("no token → 401", resp.status().as_u16() == 401, format!("status={}", resp.status()));

    let resp = client
        .get(format!("{}/v1/models", base))
        .header("Authorization", "Bearer wrong")
        .send()
        .await
        .unwrap();
    check("wrong token → 401", resp.status().as_u16() == 401, format!("status={}", resp.status()));

    let resp = client
        .get(format!("{}/v1/models", base))
        .header("Authorization", "Bearer s3cret")
        .send()
        .await
        .unwrap();
    check("correct token → 200", resp.status().as_u16() == 200, format!("status={}", resp.status()));

    handle.abort();

    // ── 10. NAT config ────────────────────────────────────────────────────
    section("NAT config");
    let cfg = NatConfig::default();
    check(
        "NatConfig defaults",
        !cfg.stun_servers.is_empty() && cfg.enable_upnp && cfg.enable_nat_pmp,
        format!(
            "stun={:?} upnp={} pmp={}",
            cfg.stun_servers, cfg.enable_upnp, cfg.enable_nat_pmp
        ),
    );
    // Best-effort STUN/UPnP probe — never fails the suite.
    let nat = ai_assistant_core::nat::discover_and_map(&cfg, 0).await;
    println!(
        "    nat probe: public_ip={:?} nat_type={} upnp={} pmp={} public_url={:?}",
        nat.public_ip, nat.nat_type, nat.upnp_success, nat.nat_pmp_success, nat.public_url
    );

    finish();
}

async fn pick_free_port() -> u16 {
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let p = l.local_addr().unwrap().port();
    drop(l);
    p
}

fn finish() {
    let p = PASSED.load(Ordering::Relaxed);
    let f = FAILED.load(Ordering::Relaxed);
    println!("\n======================================================");
    println!(" Summary: {} passed, {} failed", p, f);
    println!("======================================================");
    if f > 0 {
        std::process::exit(1);
    }
}
