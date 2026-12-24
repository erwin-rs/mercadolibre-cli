use std::process::{Child, Command, Stdio};
use std::time::Duration;

use reqwest::{Client, StatusCode};
use serde_json::{Value, json};

const BINARY: &str = env!("CARGO_BIN_EXE_mercadolibre");
const TOKEN: &str = "synthetic-initial-token-abcdefghijklmnopqrstuvwxyz";
const VERSION: &str = "2025-03-26";

struct RunningServer(Child);

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

async fn rpc(response: reqwest::Response) -> anyhow::Result<Value> {
    let response = response.error_for_status()?;
    let is_event_stream = response
        .headers()
        .get("content-type")
        .is_some_and(|value| value.as_bytes().starts_with(b"text/event-stream"));
    if !is_event_stream {
        return Ok(response.json().await?);
    }
    let raw = response.text().await?;
    let data = raw
        .lines()
        .find_map(|line| line.strip_prefix("data: ").filter(|body| !body.is_empty()))
        .ok_or_else(|| anyhow::anyhow!("RPC data missing in response"))?;
    Ok(serde_json::from_str(data)?)
}

#[tokio::test]
async fn streamable_http_can_discover_and_call_mcp_and_revokes_rotated_tokens() -> anyhow::Result<()>
{
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let state = tempfile::tempdir()?;
    std::fs::write(state.path().join("http-token"), TOKEN)?;
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    let _server = RunningServer(
        Command::new(BINARY)
            .env("MELI_MCP_STATE_DIR", state.path())
            .args(["serve", "--transport", "http", "--port", &port.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?,
    );
    let client = Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(6))
        .build()?;
    let endpoint = format!("http://127.0.0.1:{port}/mcp");
    let mut status = None;
    for _ in 0..150 {
        if let Ok(response) = client.get(&endpoint).send().await {
            status = Some(response.status());
            break;
        }
        tokio::time::sleep(Duration::from_millis(40)).await;
    }
    assert_eq!(status, Some(StatusCode::UNAUTHORIZED));
    assert_eq!(
        client
            .get(&endpoint)
            .bearer_auth(TOKEN)
            .header("Origin", "https://unrelated.invalid")
            .send()
            .await?
            .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        client
            .get(&endpoint)
            .bearer_auth(TOKEN)
            .header("Host", "unrelated.invalid")
            .send()
            .await?
            .status(),
        StatusCode::FORBIDDEN
    );

    let protected = format!("http://127.0.0.1:{port}/t/{TOKEN}/mcp");
    let response = client.post(&protected)
        .header("Accept", "application/json, text/event-stream")
        .json(&json!({
            "jsonrpc":"2.0","id":1,"method":"initialize","params":{
                "protocolVersion":VERSION,"capabilities":{},"clientInfo":{"name":"test","version":"1"}
            }
        })).send().await?;
    let session = response
        .headers()
        .get("mcp-session-id")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("session id missing"))?;
    assert_eq!(
        rpc(response).await?["result"]["serverInfo"]["name"],
        "mercadolibre_mcp"
    );
    let request = |data: Value| {
        client
            .post(&protected)
            .header("Accept", "application/json, text/event-stream")
            .header("Mcp-Session-Id", session.clone())
            .header("Mcp-Protocol-Version", VERSION)
            .json(&data)
    };
    let initialized = request(json!({"jsonrpc":"2.0","method":"notifications/initialized"}))
        .send()
        .await?;
    assert_eq!(initialized.status(), StatusCode::ACCEPTED);
    let list = rpc(
        request(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
            .send()
            .await?,
    )
    .await?;
    assert_eq!(list["result"]["tools"].as_array().map(Vec::len), Some(75));
    let audit = rpc(request(json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"meli_catalog_audit","arguments":{"export_csv":true}}})).send().await?).await?;
    assert_eq!(audit["result"]["isError"], true);
    assert!(
        audit["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("stdio")
    );
    let start = rpc(request(json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"meli_start_here","arguments":{}}})).send().await?).await?;
    assert!(
        start["result"]["structuredContent"]["recetas"]
            .get("combos")
            .is_some()
    );

    assert_eq!(
        client
            .delete(&protected)
            .header("Mcp-Session-Id", session)
            .header("Mcp-Protocol-Version", VERSION)
            .send()
            .await?
            .status(),
        StatusCode::OK
    );

    let rotated = Command::new(BINARY)
        .env("MELI_MCP_STATE_DIR", state.path())
        .args(["http-token", "--rotate", "--json"])
        .output()?;
    assert!(rotated.status.success());
    let result: Value = serde_json::from_slice(&rotated.stdout)?;
    assert_ne!(result["token"], TOKEN);
    assert_eq!(
        client.get(&protected).send().await?.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        client
            .get(&endpoint)
            .bearer_auth(TOKEN)
            .send()
            .await?
            .status(),
        StatusCode::UNAUTHORIZED
    );
    Ok(())
}

#[test]
fn native_cli_tools_describe_and_exec_work_without_mcp_server() -> anyhow::Result<()> {
    let state = tempfile::tempdir()?;
    let out_file = state.path().join("find.json");

    let tools = Command::new(BINARY)
        .args(["tools", "--search", "catalog_audit", "--json"])
        .output()?;
    assert!(
        tools.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&tools.stderr)
    );
    let tools_json: Value = serde_json::from_slice(&tools.stdout)?;
    assert_eq!(tools_json["count"], 1);
    assert_eq!(tools_json["tools"][0]["tool"], "meli_catalog_audit");

    let desc = Command::new(BINARY)
        .args(["describe", "catalog-audit"])
        .output()?;
    assert!(
        desc.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&desc.stderr)
    );
    let desc_json: Value = serde_json::from_slice(&desc.stdout)?;
    assert_eq!(desc_json["name"], "meli_catalog_audit");

    let exec_res = Command::new(BINARY)
        .env("MELI_MCP_STATE_DIR", state.path())
        .args([
            "exec",
            "find-tool",
            "--arg",
            "query=stock",
            "--out",
            out_file.to_str().unwrap(),
        ])
        .output()?;
    assert!(
        exec_res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&exec_res.stderr)
    );
    let summary: Value = serde_json::from_slice(&exec_res.stdout)?;
    assert_eq!(summary["saved"], out_file.display().to_string());
    assert!(out_file.exists());

    let env_res = Command::new(BINARY)
        .env("MELI_MCP_STATE_DIR", state.path())
        .args(["exec", "meli_start_here", "--envelope"])
        .output()?;
    assert!(
        env_res.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&env_res.stderr)
    );
    let env_json: Value = serde_json::from_slice(&env_res.stdout)?;
    assert_eq!(env_json["ok"], true);
    assert_eq!(env_json["result"]["isError"], false);
    Ok(())
}

#[test]
fn craft_cli_validates_without_credentials_or_writes() -> anyhow::Result<()> {
    let state = tempfile::tempdir()?;
    let run = |args: &[&str], ok: bool| -> anyhow::Result<Value> {
        let out = Command::new(BINARY)
            .env("MELI_MCP_STATE_DIR", state.path())
            .args(args)
            .output()?;
        assert_eq!(out.status.success(), ok, "{out:?}");
        if ok {
            Ok(serde_json::from_slice(&out.stdout)?)
        } else {
            assert!(
                out.stdout.is_empty(),
                "expected empty stdout on error: {out:?}"
            );
            assert_eq!(
                out.status.code(),
                Some(3),
                "expected validation exit 3: {out:?}"
            );
            Ok(serde_json::from_slice(&out.stderr)?)
        }
    };
    let first = run(&["schema", "--limit", "2", "--fields", "command"], true)?;
    assert_eq!(first["next_cursor"], "offset:2");
    assert_eq!(first["tools"][0].as_object().unwrap().len(), 1);
    assert_eq!(first["items"][0].as_object().unwrap().len(), 1);
    assert_eq!(
        run(
            &["shipment-costs", "--arg", "shipment_id=123", "--dry-run"],
            true
        )?["requires_confirmation"],
        false
    );
    assert_eq!(
        run(
            &[
                "call",
                "update-item",
                "--params",
                r#"{"item_id":"MLA1","changes":{"price":12}}"#,
                "--dry-run"
            ],
            true
        )?["requires_confirmation"],
        true
    );
    let write_err = run(
        &[
            "update-item",
            "--params",
            r#"{"item_id":"MLA1","changes":{"price":12}}"#,
        ],
        false,
    )?;
    assert_eq!(write_err["error"]["code"], "CONFIRMATION_REQUIRED");
    assert!(
        write_err["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--confirm")
    );
    run(
        &[
            "api-request",
            "--arg",
            "path=https://example.com",
            "--arg",
            "method=GET",
            "--dry-run",
        ],
        false,
    )?;
    run(&["shipment-history", "--dry-run"], false)?;
    run(&["claim", "--arg", "claim_id=../bad", "--dry-run"], false)?;
    assert_eq!(std::fs::read_dir(state.path())?.count(), 0);
    Ok(())
}

#[test]
fn standalone_commands_share_contract_and_confirmation_rules() -> anyhow::Result<()> {
    let state = tempfile::tempdir()?;
    let run = |args: &[&str], ok: bool| -> anyhow::Result<Value> {
        let out = Command::new(BINARY)
            .env("MELI_MCP_STATE_DIR", state.path())
            .args(args)
            .output()?;
        assert_eq!(out.status.success(), ok, "{args:?} {out:?}");
        if ok {
            Ok(serde_json::from_slice(&out.stdout)?)
        } else {
            assert!(
                out.stdout.is_empty(),
                "expected empty stdout on error: {out:?}"
            );
            Ok(serde_json::from_slice(&out.stderr)?)
        }
    };
    let version = run(&["--version", "--json"], true)?;
    assert_eq!(version["name"], "mercadolibre");
    assert_eq!(version["generator_version"], "0.6.0");
    assert_eq!(version["standard"], "agent-first-cli-2026");
    assert_eq!(version, run(&["-V", "--json"], true)?);
    assert_eq!(version, run(&["--json", "--version"], true)?);
    let schema = run(&["schema", "shipment-history"], true)?;
    assert_eq!(schema["flags"]["shipment-id"], "shipment_id");
    assert!(schema["$schema"].is_string());
    assert!(schema["output_schema"].is_object());
    assert!(schema["exit_codes"].is_object());
    assert_eq!(schema, run(&["meli-shipment-history", "--describe"], true)?);
    let direct = run(
        &["shipment-history", "--shipment-id", "00123", "--dry-run"],
        true,
    )?;
    assert!(direct["planned_actions"].is_array());
    assert_eq!(
        direct,
        run(
            &[
                "call",
                "meli_shipment_history",
                "--arg",
                "shipment_id=00123",
                "--dry-run"
            ],
            true
        )?
    );
    // A boolean flag without a value must not swallow the next option.
    let scan = run(
        &["list-items", "--seller-id", "1", "--scan", "--dry-run"],
        true,
    )?;
    assert_eq!(scan["dry_run"], true);
    // An existing file is not replaced without permission, and the refusal is a validation error.
    let existing = state.path().join("keep.json");
    std::fs::write(&existing, "keep")?;
    let existing_arg = existing.to_str().unwrap();
    let refused = run(&["start-here", "--out", existing_arg], false)?;
    assert_eq!(refused["error"]["code"], "OUTPUT_EXISTS");
    assert_eq!(std::fs::read_to_string(&existing)?, "keep");
    run(&["start-here", "--out", existing_arg, "--yes"], true)?;
    assert_ne!(std::fs::read_to_string(&existing)?, "keep");
    std::fs::remove_file(&existing)?;
    // Missing authorization is an authentication error, not a generic one.
    let unauthorized = run(&["account"], false)?;
    assert_eq!(unauthorized["error"]["code"], "AUTH_ERROR");
    assert_eq!(unauthorized["error"]["retryable"], false);
    std::fs::remove_file(state.path().join("token.lock"))?;
    let audit = run(
        &[
            "catalog-audit",
            "--stock-below",
            "3",
            "--export-csv",
            "--dry-run",
        ],
        true,
    )?;
    assert_eq!(audit["dry_run"], true);
    let write = run(
        &[
            "update-item",
            "--item-id",
            "MLA1",
            "--changes",
            r#"{"price":120}"#,
        ],
        false,
    )?;
    assert_eq!(write["error"]["code"], "CONFIRMATION_REQUIRED");
    assert!(
        write["error"]["message"]
            .as_str()
            .unwrap()
            .contains("--confirm")
    );
    let api = run(
        &[
            "api-request",
            "--method",
            "POST",
            "--path",
            "/items",
            "--dry-run",
        ],
        true,
    )?;
    assert_eq!(api["requires_confirmation"], true);
    for (mode, ok) in [("--dry-run", true), ("--yes", false)] {
        let result = run(
            &[
                "api-request",
                "--method",
                "POST",
                "--path",
                "/items",
                mode,
                "--max-bytes",
                "63",
            ],
            ok,
        )?;
        if ok {
            assert_eq!(result["truncated"], true);
            assert!(result.get("backend_succeeded").is_none());
        } else {
            assert_eq!(result["error"]["code"], "OUTPUT_BUDGET_TOO_SMALL");
        }
    }
    let find = run(
        &["find-tool", "--query", "stock", "--fields", "query"],
        true,
    )?;
    assert_eq!(find, json!({"query":"stock"}));
    let trunc = run(
        &["find-tool", "--query", "stock", "--max-bytes", "160"],
        true,
    )?;
    assert_eq!(trunc["truncated"], true);
    assert!(trunc["size_hint"]["full_bytes"].is_u64());
    assert!(trunc["recovery_hint"].is_string());
    let schema_trunc = run(&["schema", "--max-bytes", "120", "--json"], true)?;
    assert_eq!(schema_trunc["truncated"], true);
    assert!(schema_trunc["size_hint"]["full_bytes"].is_u64());
    assert_eq!(schema_trunc["size_hint"]["max_bytes"], 120);
    assert!(
        schema_trunc["recovery_hint"]
            .as_str()
            .is_some_and(|s| !s.is_empty())
    );
    let empty = run(&["schema", "--search", "zzzz_no_match_999", "--json"], true)?;
    assert_eq!(empty["total"], 0);
    assert_eq!(empty["items"].as_array().unwrap().len(), 0);
    assert_eq!(std::fs::read_dir(state.path())?.count(), 0);
    Ok(())
}
