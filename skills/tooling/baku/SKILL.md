---
name: baku
description: Set up, connect, and drive Baku for headless 3D modeling, rendering, physics, and Blender-compatible scene workflows via the ba CLI or MCP server. Use for Baku installation, MCP sessions, or 3D scene tasks.
metadata:
  source: anomalyco/baku
  license: GPL-3.0-or-later
resources:
  - https://raw.githubusercontent.com/anomalyco/baku/dev/.opencode/skills/baku/SKILL.md
  - https://raw.githubusercontent.com/anomalyco/baku/dev/README.md
  - https://raw.githubusercontent.com/anomalyco/baku/dev/.opencode/skills/baku/references/js.md
  - https://raw.githubusercontent.com/anomalyco/baku/dev/.opencode/skills/baku/references/scene.md
  - https://raw.githubusercontent.com/anomalyco/baku/dev/.opencode/skills/baku/references/animation.md
  - https://raw.githubusercontent.com/anomalyco/baku/dev/crates/ba-spec/src/guide.md
---

# Baku

Baku (`ba`, [anomalyco/baku](https://github.com/anomalyco/baku)) is a fast-moving, native, agent-first 3D engine and headless Blender-compatible runtime. Agents author scenes in confined JavaScript (Psychoscript or `ba.shape`, with no arbitrary Python) over the `ba` CLI or `ba mcp` server with atomic rollback, snapshots, inline spatial QA, and isolated GPU rendering.

## Source-of-truth order

Because Baku changes frequently, always resolve commands, flags, and API details in this order:

1. **Installed tool introspection** (`ba guide`, `ba --help`, `ba describe <command>`, or MCP `ba_guide` / `ba_describe`) wins whenever local behavior differs from cached docs.
2. **Auto-synced upstream references** in `resources/auto/` (refreshed from `anomalyco/baku`) provide offline reference before installation or when checking upstream changes.
3. **Upstream repository** (`https://github.com/anomalyco/baku`) and `ba changelog` for brand-new releases.

Consult the matching auto-synced file before acting:

| Need                                                                    | Read first                                                                        |
| ----------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| Native `ba run`, `ba.shape`, PBR presets, decals, QA, compact MCP tools | `resources/auto/anomalyco-baku-dev-.opencode-skills-baku-skill.md`                |
| Install, MCP setup, GPU workers, shader cache, farm, idle checkpoints   | `resources/auto/anomalyco-baku-dev-readme.md`                                     |
| Psychoscript / JavaScript for `bpy` users and Blender 5.3 differences   | `resources/auto/anomalyco-baku-dev-.opencode-skills-baku-references-js.md`        |
| Library append/link/override and camera matching from reference images  | `resources/auto/anomalyco-baku-dev-.opencode-skills-baku-references-scene.md`     |
| Blender 5.x actions, slots, keyframes, and per-frame shader values      | `resources/auto/anomalyco-baku-dev-.opencode-skills-baku-references-animation.md` |
| Full CLI and MCP command reference (`ba guide`)                         | `resources/auto/anomalyco-baku-dev-crates-ba-spec-src-guide.md`                   |

## 1. Install and verify

Only run installation when the user explicitly requests installing or updating Baku.

- **Linux / macOS:**

  ```bash
  curl -fsSL https://anoma.ly/release/baku/cli/stable/install | sh
  ```

- **Windows (PowerShell):**

  ```powershell
  irm https://anoma.ly/release/baku/cli/stable/install-ps1 | iex
  ```

- **Sandbox and GPU overrides:**
  - If `~/.baku` is not writable or Unix socket binds are blocked, set `BAKU_RUNTIME_DIR=/tmp/baku`.
  - If no GPU is available, set `BAKU_GPU=0` to allow CPU Cycles without GPU initialization.
- **Upstream bundled skill:** Every release bundles its own skill snapshot at `~/.local/share/baku/current/skills/baku` (Windows: `%LOCALAPPDATA%\baku\current\skills\baku`). Copy or diff against it if a local install is newer than `resources/auto/`. Use `ba update` and `ba changelog` to track releases.
- **Health check:** Verify the install with a disposable session name, then shut it down:

  ```bash
  ba --session setup session.ping
  ba --session setup session.shutdown
  ```

## 2. Connect via CLI or MCP

### CLI sessions

Pass a unique `--session <name>` (for example `film7-shot04`) or set `BAKU_SESSION` so concurrent tasks never collide on `"default"`. Inspect local active and parked sessions for the current runtime root with:

```bash
ba session.list
```

### MCP server configuration

- **Dedicated session server:** Add an MCP server named `baku` running:

  ```bash
  ba mcp --session film7-shot04
  ```

  Replace `film7-shot04` with a unique session name. Without `--session` or `BAKU_SESSION`, legacy clients share `"default"`.

- **Pooled server (shared process across folders with independent sessions):** For hosts that support pooled local MCP servers (such as OpenCode global `mcp.servers.baku`):

  ```json
  {"type": "local", "command": ["ba", "mcp"], "cwd": "~", "pool": true}
  ```

- **Catalog sizing:** Pass `--no-output-schema` for direct-tool clients to reduce catalog size; keep output schemas enabled for code-mode clients.

### MCP tool surfaces and session hygiene

Baku supports both a compact 4-tool native MCP surface (`ba_run`, `ba_call`, `ba_guide`, `ba_status`) and a stateless session-tool surface (`session_open`, `session_reset`, `session_list`, `session_shutdown`, `ba_describe`, `schema_search`, `schema_describe`). Inspect the server's advertised tool list before invoking tools.

When using stateless or pooled MCP sessions:

1. **Create or open explicitly:** Stateless MCP has no default session. Start with `session_open({session: "<name>", path: "<abs-path>"})` or `session_reset({})`. A supplied `session` name creates or replaces its scene; omitting it allocates a new anonymous ID (anonymous foreground resets expire after 10 minutes unused).
2. **Use absolute paths and idempotent keys:** Always pass absolute file paths. Set a unique `request_key` on the original `session_open` or `session_reset` call and reuse that key on retries within 24 hours.
3. **Reconnect by listing:** Reconnect to an existing session using `session_list({})` (never by reopening an already-live scene).
4. **Schema queries:** `schema_search` and `schema_describe` accept an optional `session` (any live session answers).
5. **Save and clean up:** Save scene changes before a session ends or parks, and close only sessions you created with `session_shutdown({session})`.

## 3. Discover commands from the live tool

Query the installed `ba` binary or connected MCP server before writing non-trivial scripts or flags:

```bash
ba --help
ba guide --list               # Tiered native ba.shape topics (shape, materials, shaders, rig, scene, qa, run)
ba guide <topic>              # One section, e.g. ba guide shape or ba guide "bpy to JS"
ba commands                   # Full command index
ba search <query>             # Search commands by keyword
ba describe <command> --full  # Exact parameters, schema, and examples
```

Over MCP, call `ba_guide` (compact surface) or `ba_describe` with a topic such as `{"topic": "bpy to JS"}` or a command name.

## 4. Operating rules

- **Prefer native `ba run` + `ba.shape` for new assets:** Build Z-up metric geometry (`cm()`, `mm()`), sRGB PBR materials, decals, and GPU physics natively; use Psychoscript (`script.run`, with `D = bpy.data` and `C = bpy.context`) for existing `.blend` files and legacy Blender workflows.
- **Check geometry before GPU renders:** Run fast checks (`ba lint`, `spatial.clearance`, `scene.overlaps`, or workbench/wireframe `render.contact_sheet`) before committing to high-sample Cycles renders.
- **Protect scene state:** Use `snapshot.save` and `snapshot.restore` around risky edits, save explicitly before idle shutdown/parking, and shut down only sessions started by the current task.
- **Reuse compiled shader caches in ephemeral sandboxes:** Set `BAKU_CACHE_DIR` before startup to a private writable local directory so shader compilation persists across sessions.

## Completion criteria

- **Setup or connection tasks:** `ba --session <name> session.ping` (or the connected MCP server's status/ping tool) succeeds, session naming avoids colliding on `"default"`, and any temporary verification session is shut down.
- **Modeling, editing, or rendering tasks:** Every invoked command and API matches live `ba guide` / `ba describe` output or `resources/auto/`, generated outputs are verified (spatial QA or rendered preview), modified scenes are saved, and only task-owned sessions are closed.
