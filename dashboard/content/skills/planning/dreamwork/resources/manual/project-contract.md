+++
title = "project-contract"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Project contract

Dreamwork needs a set of project facts. It reads them from the applicable
`AGENTS.md` files and the documents they link to. It never brings them from another
project, the skill or the model config.

Resolve each fact during planning and record the resolved value with its source
(file and heading) in the plan. If a fact is missing or two sources conflict, ask
the human one question at a time with a recommendation, and offer the exact
`AGENTS.md` text that would settle it so the next run does not ask again. Edit
`AGENTS.md` only if the human approves that text as part of the plan.

## Facts

| Fact | What to resolve | Default if `AGENTS.md` is silent |
| --- | --- | --- |
| Local state | Ignored directory for every run record (plan, scopes, gates, config snapshot, receipts, decisions, amendments, UAT packets) and raw logs | `.agents/dreamwork` (must be git-ignored; never force-add or commit) |
| Run branch | Branch name pattern for staged work | `dreamwork/<run-id>` |
| Command environment | How to run build, lint and test commands (shells, wrappers, required variables), and whether Git hooks such as `pre-push` need it | none: ask |
| Gates | `per_issue` gates per change type (fast, scoped checks such as targeted tests, type checks, or documentation and schema checks), `final` gates (full test suites, full builds and repository-wide hooks, run once on the combined tree and before a PR push), and the pre-commit hook command; see [verification](@/skills/planning/dreamwork/resources/manual/verification.md#gate-tiers) | none: ask |
| Services | Startup, readiness, isolation (ports, state directories), and teardown for live checks | none, if no live checks are planned |
| Issues | GitHub repository whose Issues and Milestones the run uses, and any label conventions (see [issues](@/skills/planning/dreamwork/resources/manual/issues.md)) | the repository's GitHub remote |
| `closing_policy` | How landed issues close: `pr_merge` (the pull request body carries `Closes #<number>`) or `close_on_landing` (for projects that push directly without pull requests) | `pr_merge` |
| `active_label` | Label applied to issues while a run works on them | none: no workflow label |
| `parked_label` | Label applied to issues the run parks | none: no workflow label |
| `pr_base_branch` | Branch the delivery pull request targets | the repository's default branch |
| `required_review_bots` | Bot logins whose pull request review must arrive on the current head commit before merge; check-only integrations stay under CI gating | none listed: discover bots with review requests, submitted reviews or confirmed automatic review (for example Copilot) during planning and on the PR (see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#review-threads)); `none` in `AGENTS.md` opts out |
| `review_bot_stale_minutes` | How long a required review bot's check may stay `in_progress` with no update, once every other check on the head has completed, before it counts as stalled (see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#review-threads)) | `15` |
| `pr_merge_method` | `merge`, `squash` or `rebase` | the method the repository allows; ask if it allows several |
| `pr_draft_first` | Whether the delivery pull request opens as a Draft and clears CI before it is marked ready for review (`true`), or opens ready for review (`false`); see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#draft-stage) | `true` (falls back to ready for review if the repository's GitHub plan rejects Draft pull requests) |
| Commits | Message convention, hook environment, attribution | the repository's existing history style |
| Evidence | Path portability, secret handling, what stays local | repository-relative paths for repository files, `.agents/dreamwork/<run-id>/...` paths for local state, no secrets, run records and raw logs never committed |
| UAT launch | Command and checkout to start the app for a human, how to reach it (URL, window), and teardown | none: ask during planning if any issue has UAT items |
| Visual capture | How agents capture screenshots or recordings of UI states for review | none: plan per issue or note the gap |
| Human-only checks | Checks that cannot be automated (physical keys, real devices, taste) and approved automated substitutes | none |
| Specs and decisions | Where component specs and settled decisions live, and which to read per area | whatever `AGENTS.md` routes to |

Defaults are generic conveniences. State them in the plan so approval covers them.

## Rules

- Applicable `AGENTS.md` instructions are mandatory even when they repeat or exceed
  this skill. When they conflict with this skill on project matters (commands,
  paths, conventions), the project wins. On workflow authority (human gates, review
  independence, landing), this skill wins; raise the conflict in the plan.
- Resolve paths against the initiating repository root and reject anything that
  escapes it after resolving symlinks.
- Local state must be git-ignored before the run writes to it. Before creating
  any run file, confirm that the run directory itself is excluded, not only some
  file types: `git check-ignore -v <local_state_dir>/<run-id>/` and representative
  paths such as `<local_state_dir>/<run-id>/run.json` and
  `<local_state_dir>/<run-id>/logs/probe.log` must all match a rule that names
  the directory or a parent of it. A pattern such as `*.md` that ignores only
  some records does not count. If it is not ignored, propose a directory rule in
  the local exclude file (`git rev-parse --git-path info/exclude`, for example
  `/.agents/dreamwork/`) in chat; prefer it to a `.gitignore` entry, which would
  leave an uncommitted change that blocks the clean checkout execution needs.
  Apply it only on the human's yes, verify it with the same probe, and only then
  create the run directory; record the setup in `plan.md`. Local state holds run
  records only, never instruction files or source the project builds.
- Host tools such as T3 Code's PR tools run `git push` outside the project's
  shells. When the repository's `pre-push` hooks depend on the command environment
  (for example a Nix or `devenv` shell, a virtualenv or a container wrapper), push
  through that environment before calling `pull_request_create`, and use it for
  every repair push (see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#opening-the-pr)).
- Pass the resolved contract to children as text and paths in their briefs. A child
  rereads `AGENTS.md` in its own checkout and reports any difference.
- Dreamwork handles one repository per run. Escalate multi-repository requests
  during planning.

## Suggested `AGENTS.md` section

Offer something like this when facts are missing. Fill in real values; never commit
placeholders.

```markdown
## Dreamwork

- Local state: `.agents/dreamwork` (git-ignored; run records are never committed).
- Issues: GitHub Issues and Milestones on `<owner>/<repo>`.
- Closing policy: `pr_merge`; active label: `<label or none>`; parked label: `<label or none>`.
- Pull requests: base branch `<branch>`; required review bots: `<logins or none>`; review bot stale minutes: `<minutes>`; merge method: `<merge, squash or rebase>`; draft first: `<true or false>`.
- Command environment: <how to run commands>.
- Gates: <checks per change type> for each issue, <list> as final gates, and <command> for hooks.
- Services: <start, readiness, isolation variables, teardown>.
- UAT launch: <command, checkout, URL or window, teardown>.
- Visual capture: <screenshot or recording method>.
- Human-only checks: <list and approved substitutes>.
```

