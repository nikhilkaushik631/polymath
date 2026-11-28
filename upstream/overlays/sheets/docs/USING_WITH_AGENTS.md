# Use Iris Sheets with coding agents

The combined **Polymath** application now lives in [Polymath](../../polymath/docs/USING_WITH_AGENTS.md): Reader, Writer, Sheets and Slides share one native window and one installer. This repository still supplies its editor engine and the standalone application.

Claude Code and Codex can create, inspect, edit, render, and save documents through the existing Rust engine. This guide is for authoring documents; [AGENT_GUIDE.md](AGENT_GUIDE.md) is for developing the application.

## Connect Claude Code or Codex

This checkout has machine-local `.mcp.json` (Claude Code) and `.codex/config.toml` (Codex) entries named `sheets`. Open this project in your coding client and start a fresh session. Accept the client's project trust / MCP prompt if shown. Existing conversations do not automatically acquire newly configured tools. These settings are ignored by Git because they contain this computer's absolute paths; no global client settings are changed.

The entry runs `/bin/sh /absolute/path/to/sheets/packaging/agent-mcp.sh live`. On macOS it opens a dedicated Iris Sheets window on `127.0.0.1:17979`, or reconnects to that window. It does not open, replace, save, or close a document by itself. Normal launches of Iris Sheets remain independent of this agent window. The window stays open after the coding client disconnects; save your work and close it normally when finished. Work with one editing agent at a time in a shared window.

You can also double-click **Launch Iris Sheets for Agents.command** before starting the client. The helper checks the listening process belongs to this checkout before connecting. If another process occupies the port it reports an error. Startup diagnostics are in `target/agent-runtime/app.log`. The helper requires the built app and CLI; it never builds or downloads during an MCP handshake.

For background generation, change the final argument from `live` to `headless` in the client config. A headless session is independent of the visible app and ends with the agent connection; save the output before ending it. Headless mode also works without the macOS launcher.

### Use from a presentation or document project

You do not have to keep your work in the application source repository. In the folder where you create your documents, configure the same helper using its **absolute path**. For Claude Code, merge this entry into that folder's `.mcp.json`, keeping any existing servers:

```json
{
  "mcpServers": {
    "sheets": {
      "type": "stdio",
      "command": "/bin/sh",
      "args": ["/absolute/path/to/sheets/packaging/agent-mcp.sh", "live"]
    }
  }
}
```

For Codex, merge this table into that folder's `.codex/config.toml`:

```toml
[mcp_servers.sheets]
command = "/bin/sh"
args = ["/absolute/path/to/sheets/packaging/agent-mcp.sh", "live"]
startup_timeout_sec = 30
tool_timeout_sec = 120
```

Replace the example path with the actual checkout path; if you move the checkout, update existing connections too. Start the client in that project and trust it. `claude mcp get sheets` checks Claude's connection; `codex mcp get sheets` checks whether Codex loaded the entry (it does not test a tool call). If Codex reports no such server, check the working folder and project trust. For a slower Mac, start the agent window first or launch Claude with `MCP_TIMEOUT=30000 claude`.

These settings follow the [Codex MCP configuration](https://developers.openai.com/codex/mcp/), [Codex project trust](https://developers.openai.com/codex/config-basic/), and [Claude Code project MCP configuration](https://code.claude.com/docs/en/mcp). No API key is needed by the Iris connection. Iris runs document operations locally; the coding client's own model and data settings still determine where its prompts, returned text, and previews are processed.

## User-selected local folders

In a live app, `execute_command` can invoke `ui.folders.list` to inspect folders already selected by the user. `ui.folders.choose` opens the native picker; let the user complete or cancel it. `ui.folders.remove {"path":"/selected/folder"}` stops listing that folder without deleting its files. These are GUI commands and are unavailable in a headless document session. Access to a chosen folder does not expand the scope of the authoring task.

## Working agreement for an editing agent

- Read the brief and inspect the active document before changing it. In live mode the user may already have unsaved work. Do not start a new document or open a different file just to discover state.
- Prefer structured document tools and command IDs over screen coordinates. Read the current tool schema and discover parameters instead of guessing them. Use absolute paths for all input and output files.
- Edit only the requested document. For a new deliverable, use a new output path. Keep the original file when asked to make a revised copy. Never silently close dirty documents or dismiss a save prompt.
- Inspect after a group of edits, render the result, and look at it. A successful command alone does not prove the output looks right. Inspect again after a transport error before retrying a mutation: the edit may already have happened.
- Save an editable source file and the requested exports. Read back the saved result, report the exact paths, and mention any rendering or format limitations actually encountered.
- Use the black/white/gray Iris interface. Preserve document colors unless the brief asks to change them. Do not add external downloads or assets to a local authoring workflow without a reason in the task.

## Build and check a workbook

Start with `inspect_workbook`, then `read_range` for the range you intend to edit. Use `new_workbook {}` for a new deliverable or `open_workbook {"path":"/absolute/input.xlsx"}` for an existing one. Prefer rectangular range writes to one call per cell:

```text
write_range {"range":"A1","values":[["Task","Hours"],["Outline",2],["Design",3],["Total","=SUM(B2:B3)"]]}
get_cell {"cell":"B4"}
save_workbook {"path":"/absolute/output/plan.xlsx"}
```

The calculated total must be 5. Strings beginning with `=` are formulas. Read formulas and calculated values back with `read_range`; confirm the active sheet and use sheet-qualified references when needed. Do not replace formulas with hardcoded values unless requested.

`format_range`, `create_table`, and `insert_chart` handle presentation. Discover other commands with `list_commands {"search":"…"}` and invoke them with `execute_command`. Discover supported functions with `list_functions`; do not assume Excel feature parity. Preserve unrelated sheets and existing data. Verify totals and reference ranges, then save `.xlsx` and reopen it in a separate headless session.

In live mode, `screenshot {"path":"/absolute/output/workbook-preview.png"}` saves a window PNG; use your coding client's image viewer to inspect it. This tool returns file metadata, not an embedded image. Headless mode does not provide a window screenshot.

Example request:

> Use Iris Sheets to build a project budget from this data. Keep formulas editable, verify totals, check the visible sheet, and save an XLSX in my output folder.

See [MCP tools](mcp.md) and [the control protocol](control-protocol.md).

## Native screenshot readiness

In local macOS checks, a first window capture after launch or an appearance change occasionally omitted page/cell content; a subsequent capture showed it correctly. Keep the window visible, allow rendering to settle, and retry the capture once before diagnosing document loss. Confirm content with the document inspection and page/sheet rendering tools. This limitation concerns native window captures; do not recreate or overwrite a document because of an empty screenshot.
