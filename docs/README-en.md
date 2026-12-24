# Mercado Libre CLI for AI agents

A standalone seller CLI. Run `mercadolibre` directly without a server or a generator. Ask an agent that can run commands on your computer to check listings, inventory, orders, shipping delays, buyer questions or promotions. The project is independent of Mercado Libre.

> Follow https://github.com/erwin-rs/mercadolibre-cli/blob/main/docs/AGENT_INSTALL.md to connect Mercado Libre on this computer. Verify the release checksum. Reuse my existing connection if present. Walk me through authorization if needed. Show me active listings with fewer than three units. Make no changes.

The [release](https://github.com/erwin-rs/mercadolibre-cli/releases/latest) includes prebuilt native binaries for Windows 11 x64, macOS on Apple Silicon and Intel, and Linux x86-64. An agent can invoke the Windows executable directly with zero compilers or runtimes required (no Rust, C compiler, Node.js, Python, or separate Cli-craft installation). Version `0.5.4` complies with **Cli-craft 0.5.0 Gold (8/8 gates)** (`agent-first-cli-2026`).

## Agent workflow

Use the local path in place of ML. The [JSON index](commands.json) includes 75 operations and their input schemas.

```text
ML tools -s shipment
ML schema shipment-history
ML shipment-history --shipment-id 123 --dry-run
ML doctor --offline --json
```

A dry run validates the input locally. Real calls require the seller's OAuth authorization. Writes through direct commands or `call` require `--confirm` (alias `--yes`). Show the seller a preview and wait for approval. Never put secrets in chat. Local tokens, settings and business rules are stored unencrypted in the user's state directory. Limit access and avoid sharing buyer data with the agent unnecessarily.

Starting with 0.5.3 (and aligned with Cli-craft 0.5.0 in 0.5.4, including `generator_version: "0.5.0"` and progressive `--max-bytes` truncation metadata), a write needs at least 64 bytes if you set `--max-bytes`. If you receive `OUTPUT_AFTER_SUCCESS` or a truncated response with `backend_succeeded: true`, the write succeeded. Do not retry it. Verify the change with a read-only query.

Unreleased: aligned with Cli-craft 0.6.0 (`generator_version: "0.6.0"`). API errors now exit with `3`, `4`, `5` or `6` according to the HTTP status, a write is never reported as retryable, and `--out` does not replace an existing file unless a read adds `--yes`.

Existing MCP clients can keep using `serve` and the same `meli_*` tools. Preserve the state directory when upgrading. Run `install` only for optional MCP registration.
