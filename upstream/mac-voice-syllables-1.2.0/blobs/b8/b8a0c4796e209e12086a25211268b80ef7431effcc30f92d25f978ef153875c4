# Use Iris Reader with coding agents

The combined **Polymath** application now lives in [Polymath](../../polymath/docs/USING_WITH_AGENTS.md): Reader, Writer, Sheets and Slides share one native window and one installer. This repository still supplies its editor engine and the standalone application.

Iris Reader exposes local PDF tools over stdio MCP. This is a headless document session, independent of the visible Reader window. For application development, see [AGENT_GUIDE.md](AGENT_GUIDE.md).

## Connect

The optional MCP feature has been built for this checkout. Rebuild it explicitly if you replace the CLI:

```sh
CARGO_BUILD_JOBS=1 cargo build --locked --release -p iris-reader-cli --features mcp
```

Machine-local `.mcp.json` and `.codex/config.toml` entries named `reader` are installed in this checkout. Start a fresh Claude Code or Codex session here and accept the client's project trust / MCP prompt if shown. They run `iris-reader-cli mcp --compact --root /absolute/path/to/reader`. The root confines document reads and writes to this checkout; put task files in a folder under it or explicitly change the root to your document project. No global client settings were modified. These absolute-path configs are ignored by Git and must be recreated when moving the checkout.

To connect from a different document project, merge the following entry into its `.mcp.json`, preserving other servers and replacing both example paths:

```json
{
  "mcpServers": {
    "reader": {
      "type": "stdio",
      "command": "/absolute/path/to/reader/target/release/iris-reader-cli",
      "args": ["mcp", "--compact", "--root", "/absolute/path/to/document-project"]
    }
  }
}
```

The equivalent Codex table in that project's `.codex/config.toml` is:

```toml
[mcp_servers.reader]
command = "/absolute/path/to/reader/target/release/iris-reader-cli"
args = ["mcp", "--compact", "--root", "/absolute/path/to/document-project"]
startup_timeout_sec = 30
tool_timeout_sec = 120
```

See [Codex MCP](https://developers.openai.com/codex/mcp/), [Codex project trust](https://developers.openai.com/codex/config-basic/), and [Claude Code project MCP](https://code.claude.com/docs/en/mcp). Existing agent sessions need to reload their tools. Iris processes files locally; the coding client's model settings determine where returned text and previews are processed.

## Read, edit, and verify a PDF

1. Call `doc_inspect {}` to discover any already-open documents. Open the requested PDF with `doc_open {"path":"input.pdf"}` and keep its returned document ID.
2. Use `command_list {"doc":1,"filter":"rotate"}` or compact `tool_search` to discover capabilities and their current schemas. Use the actual returned ID instead of the example `1`.
3. Read text and render relevant pages before editing. `render_preview {"doc":1,"page":1,"max_side":1024}` returns a PNG. Reader page numbers are one-based; the automation tools use points with a top-left origin. Read each tool schema for geometry and page-box details.
4. Apply only requested changes. `command_run {"id":"page.rotate","params":{"doc":1,"degrees":90}}` is an example; inspect the command schema for page selection and other options. Review per-step errors in batches; earlier successful steps are not rolled back.
5. Save to a new path with `doc_save` when producing a revised copy; preserve the source. Reopen and inspect the saved PDF, then report the output path. Never discard dirty documents silently. Save before disconnecting the headless MCP session.

For a live Reader window, use the separate token-authenticated CLI control interface described in [AGENT_GUIDE.md](AGENT_GUIDE.md#inspect-the-real-ui) and [the control implementation](../crates/ui-egui/src/control.rs). The MCP session does not mirror that window. Do not print or copy its control token into prompts or client config.

See [mcp.md](mcp.md) and [the automation tool reference](../crates/automation/README.md) for all tools and constraints.

## Native screenshot readiness

In local macOS checks, a first window capture after launch or an appearance change occasionally omitted page/cell content; a subsequent capture showed it correctly. Keep the window visible, allow rendering to settle, and retry the capture once before diagnosing document loss. Confirm content with the document inspection and page/sheet rendering tools. This limitation concerns native window captures; do not recreate or overwrite a document because of an empty screenshot.
