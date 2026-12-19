# Use Iris Slides with coding agents

The combined **Polymath** application now lives in [Polymath](../../polymath/docs/USING_WITH_AGENTS.md): Reader, Writer, Sheets and Slides share one native window and one installer. This repository still supplies its editor engine and the standalone application.

Claude Code and Codex can create, inspect, edit, render, and save documents through the existing Rust engine. This guide is for authoring documents; [AGENT_GUIDE.md](AGENT_GUIDE.md) is for developing the application.

## Connect Claude Code or Codex

This checkout has machine-local `.mcp.json` (Claude Code) and `.codex/config.toml` (Codex) entries named `slides`. Open this project in your coding client and start a fresh session. Accept the client's project trust / MCP prompt if shown. Existing conversations do not automatically acquire newly configured tools. These settings are ignored by Git because they contain this computer's absolute paths; no global client settings are changed.

The entry runs `/bin/sh /absolute/path/to/slides/packaging/agent-mcp.sh live`. On macOS it opens a dedicated Iris Slides window on `127.0.0.1:17990`, or reconnects to that window. It does not open, replace, save, or close a document by itself. Normal launches of Iris Slides remain independent of this agent window. The window stays open after the coding client disconnects; save your work and close it normally when finished. Work with one editing agent at a time in a shared window.

You can also double-click **Launch Iris Slides for Agents.command** before starting the client. The helper checks the listening process belongs to this checkout before connecting. If another process occupies the port it reports an error. Startup diagnostics are in `target/agent-runtime/app.log`. The helper requires the built app and CLI; it never builds or downloads during an MCP handshake.

For background generation, change the final argument from `live` to `headless` in the client config. A headless session is independent of the visible app and ends with the agent connection; save the output before ending it. Headless mode also works without the macOS launcher.

### Use from a presentation or document project

You do not have to keep your work in the application source repository. In the folder where you create your documents, configure the same helper using its **absolute path**. For Claude Code, merge this entry into that folder's `.mcp.json`, keeping any existing servers:

```json
{
  "mcpServers": {
    "slides": {
      "type": "stdio",
      "command": "/bin/sh",
      "args": ["/absolute/path/to/slides/packaging/agent-mcp.sh", "live"]
    }
  }
}
```

For Codex, merge this table into that folder's `.codex/config.toml`:

```toml
[mcp_servers.slides]
command = "/bin/sh"
args = ["/absolute/path/to/slides/packaging/agent-mcp.sh", "live"]
startup_timeout_sec = 30
tool_timeout_sec = 120
```

Replace the example path with the actual checkout path; if you move the checkout, update existing connections too. Start the client in that project and trust it. `claude mcp get slides` checks Claude's connection; `codex mcp get slides` checks whether Codex loaded the entry (it does not test a tool call). If Codex reports no such server, check the working folder and project trust. For a slower Mac, start the agent window first or launch Claude with `MCP_TIMEOUT=30000 claude`.

These settings follow the [Codex MCP configuration](https://developers.openai.com/codex/mcp/), [Codex project trust](https://developers.openai.com/codex/config-basic/), and [Claude Code project MCP configuration](https://code.claude.com/docs/en/mcp). No API key is needed by the Iris connection. Iris runs document operations locally; the coding client's own model and data settings still determine where its prompts, returned text, and previews are processed.

## User-selected local folders

In a live app, `run_command` can invoke `ui.folders.list` to inspect folders already selected by the user. `ui.folders.choose` opens the native picker; let the user complete or cancel it. `ui.folders.remove {"path":"/selected/folder"}` stops listing that folder without deleting its files. These are GUI commands and are unavailable in a headless document session. Access to a chosen folder does not expand the scope of the authoring task.

## Working agreement for an editing agent

- Read the brief and inspect the active document before changing it. In live mode the user may already have unsaved work. Do not start a new document or open a different file just to discover state.
- Prefer structured document tools and command IDs over screen coordinates. Read the current tool schema and discover parameters instead of guessing them. Use absolute paths for all input and output files.
- Edit only the requested document. For a new deliverable, use a new output path. Keep the original file when asked to make a revised copy. Never silently close dirty documents or dismiss a save prompt.
- Inspect after a group of edits, render the result, and look at it. A successful command alone does not prove the output looks right. Inspect again after a transport error before retrying a mutation: the edit may already have happened.
- Save an editable source file and the requested exports. Read back the saved result, report the exact paths, and mention any rendering or format limitations actually encountered.
- Use the black/white/gray Iris interface. Preserve document colors unless the brief asks to change them. Do not add external downloads or assets to a local authoring workflow without a reason in the task.

## Create and revise a presentation

The `iris-slides` server exposes 25 tools. Start with `inspect_document`; in live mode `call_app {"method":"ui.inspect"}` also reports the open tabs, paths, and dirty state. `list_commands {"filter":"format."}` discovers additional formatting commands, which run through `run_command {"command":"…","params":{…}}`.

For a new deck, the minimal tool sequence is:

```text
new_presentation {"blank":true}
add_slide {"layout":"blank"}
add_text_box {"x":64,"y":100,"w":810,"text":"Project overview","size":44,"color":"#111111"}
add_text_box {"x":64,"y":220,"w":810,"text":"Purpose, progress, and the next decision.","size":25,"color":"#444444"}
inspect_slide {"index":0}
render_slide {"slide":0,"scale":1}
save_presentation {"path":"/absolute/output/project-overview.pptx"}
export {"path":"/absolute/output/project-overview.pdf"}
```

Create the output directory first using the coding client's file tools. `blank:true` avoids an unwanted first title slide. `add_slide` inserts after the current slide. To edit an existing deck use `open_presentation` when needed, then `go_to_slide`, `inspect_slide`, and `set_text {"id":<returned shape id>,"text":"…"}`. Use the returned IDs; never assume placeholder IDs. `insert_picture`, `insert_table`, and `insert_chart` create editable content. `batch` stops on the first error by default; earlier successful steps are not rolled back.

MCP slide indices are **zero-based**. Coordinates are slide points, origin at the top-left; read `slideSize` from `inspect_document` rather than assuming every deck is 960×540. The CLI's separate `render --slide` argument is **one-based**. Text boxes can grow in height, so inspect their final bounds.

After editing, check every slide: title and body text, overflow, clipping, intended overlap, chart labels, image proportions, and readable font sizes. `render_slide` returns an image directly to the agent. `screenshot` shows the whole live application; it is not a substitute for reviewing every slide. Save `.pptx` for PowerPoint interchange and optionally `.deckcraft` for the native source. Export PDF or PNG when requested. Reopen the saved PPTX in a separate headless session to check interchange without disturbing the user's live deck.

Example request:

> Use Iris Slides to turn this brief into a six-slide presentation. Show the work in the app, inspect and render every slide, then save an editable PPTX and a PDF in my output folder. Keep the deck concise and monochrome.

See [MCP tools](mcp.md) and [the control protocol](control-protocol.md) for the complete reference.
