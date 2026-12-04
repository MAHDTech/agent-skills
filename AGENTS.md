# Agent Skills Repository

## Overview

This repository houses AI Agent skills that work across multiple agent tools: _Claude Code_, _OpenCode_, _Goose_, and _Antigravity CLI_. They all read the same Anthropic-style `skills/<name>/SKILL.md` format, so a single skill runs everywhere.

See the [README.md](./README.md) for an overview of the project and available skills.

## Structure

- **Self-Contained Skill & Cross-Reference Policy:** Skills must stand alone without implicit dependencies. Cross-references (via `/skill-name` command invocations or relative Markdown links) are strictly forbidden across skills unless both skills explicitly declare membership in the same cohesive group via `metadata.group`. The seven standard groups are: `authoring`, `github`, `planning-pipeline`, `review`, `guards`, `nutanix`, and `slop`. Orchestrator meta-skills that require sibling skills rather than running standalone must declare `metadata.kind: meta`, list required same-group siblings in `metadata.requires` (comma-separated flat string, validated by `ask skills lint`), and include a `**Meta-skill dependencies:**` note at the top of `SKILL.md`. As exceptions, the universal router (`skill-router`) and all archived skills in `skills-archive/` are exempt as cross-reference sources. Live skills must never cross-reference archived skills.
- Skills live under `skills/<category>/<name>/SKILL.md`, grouped by topic (engineering, game-development, planning, review, github, reflection, writing, authoring, tooling, guards), with an `in-progress/` lifecycle bucket for drafts. Retired skills move to the top-level `skills-archive/<category>/<name>/` tree (same layout, original category kept): they stay on the dashboard for reference, but the installer and `npx skills add` never install them, and `ask skills sync` removes any local links to them. Archived skills carry `metadata.archived` (date) and optionally `metadata.replaced-by` (the successor's name) in their frontmatter; see the `skill-archive` skill.
- Names are prefix-free kebab-case; each folder name matches the skill `name` in its frontmatter.
- Every promoted custom skill must declare `policy.allow_implicit_invocation` explicitly in `agents/openai.yaml`, matching the inverse of `disable-model-invocation` in `SKILL.md` (omitted means `false`). Use concise discovery descriptions and follow the invocation criteria in the `skill-creator` skill. Vendor snapshots and archived skills are excluded from this policy.
- Vendor snapshots live in `skills/vendor/<vendor>/<skill>/` and are declared in `vendor-skills.yaml`. The Rust downloader regenerates them, preserving upstream files and overwriting local edits. Vendor files are exempt from local authoring conventions, including punctuation, resource layout, and cross-skill grouping; import validation and unique active names still apply. Failed downloads retain the last successful snapshot while other vendors continue. Upstream removals delete the managed snapshot rather than archive it; Git retains its history. Never run documentation resource downloads or cleanup against vendor-owned files.
- Additional scripts, documentation, static assets, or reference files live under a skill's `resources/` directory, split by ownership into exactly two subdirectories: `resources/auto/` (downloader-owned - (re)fetched from the skill's `resources:` frontmatter URLs by `ask skills download-resources`, safe to wipe; `ask skills clean-resources` removes only this) and `resources/manual/` (hand-authored; tooling never touches it). No files may sit directly in `resources/`; lint enforces this.
- **CRITICAL LINKING RULE:** Never use absolute `file:///` URLs referencing local paths (e.g., `file:///home/...`). Always use relative paths for links referencing files within the repository (e.g., `../../tooling/prek/SKILL.md`). This ensures paths do not leak local user directories and resolve correctly in CI and other environments.
- **CRITICAL STYLE RULE:** Never use em-dashes (Unicode U+2014) in any markdown, code comments, commit messages, PR descriptions, or skill files. Always use standard hyphens (`-`), colons, commas, parentheses, or separate sentences instead.
- **CRITICAL MARKDOWN & CODE FENCE RULE:** All markdown (including `SKILL.md`, docs, and PR descriptions) MUST strictly comply with markdownlint:
  - **Always specify a code fence language (MD040):** Never use bare triple backticks (` ``` `). Always specify a language tag (e.g., ` ```bash `, ` ```typescript `, ` ```text `, ` ```yaml `, ` ```markdown `, ` ```json `).
  - **Always surround code fences with blank lines (MD031):** Every fenced code block MUST be preceded and followed by a blank line. When nested inside lists, separate the list item header and the code block with a blank line, and place a blank line after the closing fence.
  - **Always ensure markdownlint compliance:** All markdown must cleanly pass markdownlint before finishing any task.
- Consumers install with `npx skills add MAHDTech/agent-skills`. See [docs/install.md](./docs/install.md) for details. Note that skills do not need to be published to the npm registry; the installer CLI fetches them directly from this GitHub repository.

## Development

- Use Conventional Commits for both PR titles and commit messages: `type(scope): description`, with an optional scope and `!` before the colon for breaking changes. Use lowercase types such as `feat`, `fix`, `docs`, `refactor`, `test`, `ci`, or `chore`. For example: `fix: Enable CRAP baseline and badge recording`. Apply this format to automated PRs as well.
- Environment: This project requires `devenv`. Always check if `devenv` is active. Run ad-hoc commands inside the devenv shell with `devenv --no-tui shell -- <command>`.
- ⚠️ **CRITICAL WARNING**: Always pass the `--no-tui` flag when running `devenv` commands (e.g., `devenv --no-tui shell`, `devenv --no-tui test`) in automated or AI agent environments to disable the interactive terminal interface and prevent commands from getting stuck.
- **CRITICAL LINTING RULE:** NEVER run individual linters directly (e.g., `devenv --no-tui shell -- markdownlint .`). All linters and pre-commit hooks (managed via `prek`, see the [prek](skills/tooling/prek/SKILL.md) skill) MUST be configured and run inside `devenv.nix`.
- **CRITICAL HOOK RUNNER RULE:** The standalone `pre-commit` CLI tool and package are DEPRECATED and MUST NOT be used or added to `devenv.nix` (e.g., NEVER add `pkgs.pre-commit` or `pre-commit` package/input). Differentiate between "pre-commit" (the Git lifecycle hook stage) and `prek` (the actual CLI binary tool). Always use `prek` (e.g., `pkgs.prek` or `git-hooks`).
- **CRITICAL TESTING RULE:** ALWAYS run tests via `devenv --no-tui test` or the `run-tests` wrappers. This is the single guaranteed path.
- If a specific linter or `prek` hook check doesn't exist, check the devenv MCP server or devenv agent docs. If you STILL don't find it, ask the user for confirmation.
- Runtime: Rust toolchain via devenv. The native `ask` CLI binary in `crates/ask-cli` manages skills and the dashboard.
- CLI Tool: `ask` (or `cargo run -p ask-cli --`). Subcommands include `ask skills` for catalog management and `ask dashboard` for site operations. An interactive TUI is available via `ask tui` or bare `ask`.

## devenv

Everything runs inside the `devenv` environment defined in `devenv.nix`.

| Command                                     | Use it to                                                                                |
| ------------------------------------------- | ---------------------------------------------------------------------------------------- |
| `devenv --no-tui shell -- <command>`        | Run one command inside the environment.                                                  |
| `devenv --no-tui test`                      | Run every hook, the Rust tests, and the dashboard site test. This is what CI runs.       |
| `devenv up`                                 | Start the dashboard dev loop (see [Dashboard](#dashboard)). Long-running; stop it after. |
| `devenv --no-tui --refresh-eval-cache test` | Re-evaluate `devenv.nix` first. Use after editing it if a new script is "not found".     |

- Scripts declared under `scripts` in `devenv.nix` (`ask`, `skills`, `dashboard`, `dashboard-test`, `dashboard-watch`, `tera-templates`, `crap`, `codeql-run`) are on `PATH` inside the shell. Give every script a `description`; the shell banner lists them.
- Run `git commit` inside the environment (`devenv --no-tui shell -- git commit ...`) so the hooks find their tools.
- Stage new files before `devenv --no-tui test`: the hooks only check files Git tracks.

### devenv.nix style

- **Use `with pkgs;` for package lists.** Avoid repeating `pkgs.` on every element.

  ```nix
  # Bad
  packages = [
    pkgs.git
    pkgs.jq
    pkgs.ripgrep
  ];

  # Good
  packages = with pkgs; [
    git
    jq
    ripgrep
  ];
  ```

- **Define each top-level attribute set once and always use long-form nested attribute sets instead of dotted paths**, even for a single leaf option. Repeating a dotted prefix (`scripts.foo.exec = ...; scripts.bar.exec = ...;`) triggers `statix` warning `W20` (`The key 'scripts' is first assigned here ... repeated here ...`) and fails linting, and long-form blocks stay trivial to expand later.

  ```nix
  # Bad: triggers statix W20 ("The key `scripts` is first assigned here ... repeated here")
  scripts.build.exec = "cargo build";
  scripts.check.exec = "cargo check";
  git-hooks.hooks.thing.enable = true;

  # Good
  scripts = {
    build = {
      exec = "cargo build";
    };
    check = {
      exec = "cargo check";
    };
  };

  git-hooks = {
    hooks = {
      thing = {
        enable = true;
      };
    };
  };
  ```

- Apply the same nested long-form rule to `scripts`, `processes`, `env`, `languages`, `git-hooks`, and every other attribute set.
- Format with `nixfmt` and keep `statix check devenv.nix` and `deadnix devenv.nix` clean. `nixfmt` and `deadnix` run as hooks.

## Dashboard

- To build: `ask dashboard build` - syncs content, builds CSS, renders the site, and indexes it (all-in-one).
- To serve: `devenv up` - Zola live reload, Tailwind watch, and a watcher that regenerates content and the search index when a skill changes. `ask dashboard serve` does the same without devenv processes.
- Search index only: `ask dashboard index` (regenerates content and the development Pagefind index from a scratch build).
- CSS only: `ask dashboard css` (escape hatch; `build` already does this).
- Lint only: `ask dashboard lint` (verifies committed dashboard content matches generated artifacts; read-only). `ask dashboard lint --fix` regenerates the content in place first; the Dashboard Lint commit hook runs it that way, so a commit that changes a skill stops once for `git add`.
- Site test: `dashboard-test` (builds into a scratch directory and checks the rendered output; part of `devenv --no-tui test`).
- The dashboard shares its design system with mahdtech.com. Keep token, class, and component names aligned with that site, and add repeated markup as a `ui.*` component in `templates/macros/ui.html`. See [docs/dashboard.md](./docs/dashboard.md).

## Behaviour

Follow the behavioural guidelines that reduce common LLM coding mistakes: think before coding (surface assumptions and tradeoffs instead of guessing), keep changes simple and surgical (minimum code, touch only what the request needs), and drive every task to a verified success criterion. They bias toward caution over speed - for trivial tasks, use judgment.

The canonical, full version lives in the `agent-guidelines` skill: [skills/tooling/agent-guidelines/SKILL.md](skills/tooling/agent-guidelines/SKILL.md). Keep that file as the source of truth; this section is only a summary.
