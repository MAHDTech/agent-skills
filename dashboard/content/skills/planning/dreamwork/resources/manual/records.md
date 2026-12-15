+++
title = "records"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Run records

Records support review and recovery. They are not locks, transactions or verified
identity. When records disagree with Git, GitHub or T3, reconcile before acting.

Run records never enter Git. Every plan, snapshot, receipt, log and decision lives
in git-ignored local state under `<local_state_dir>/<run-id>/` (default
`.agents/dreamwork/<run-id>/`) in the initiating source checkout. Nothing is
committed to record a proposal, an approval or a landing, so the captured branch
only ever receives reviewed product commits. Durable human-facing summaries live on
GitHub: one landing summary comment per issue and the Dreamwork PR summary in the
pull request description.

## Local state layout

```text
<local_state_dir>/<run-id>/
  plan.md               goal, research summary, issues, contract, PR UAT checklist
  scopes.json           per issue: initial paths and declared boundaries
  gates.json            gate plan (see verification)
  config.json           effective config snapshot
  proposals/<proposal_hash>/  immutable copies of the four proposal files
  approval.json         approval identity, issue_map, milestone
  run.json              live state (version 4)
  status.md             human-readable progress
  events.jsonl          append-only transitions
  decisions.jsonl       autonomy decisions
  research/             Researcher reports
  council/              plan review receipts
  amendments/           Tier B proposals with council receipts
  issues/<issue-key>/   child outputs: receipts, summaries, preflights, progress
  verification/         final merged sweep and verification receipts
  uat/                  pause reports and PR UAT decisions
  logs/                 raw command logs
```

The local state directory must be git-ignored; never force-add anything under it.
It holds no issue sources or instruction files. Issue keys are safe path components
for GitHub issues, conventionally `issue-<number>` (for example `issue-42`). Run IDs
are unique safe path components, conventionally `<slug>-<yyyymmdd>-<nn>`.

Children work in their own worktrees, where local state is absent. They read and
write it in the source checkout through the absolute paths in their brief and
record those files by canonical `.agents/dreamwork/<run-id>/...` paths (see the
[child contract](@/skills/planning/dreamwork/resources/manual/child-contract.md)). That prefix is logical: the Architect maps it
to `<local_state_dir>/<run-id>/` when the project configures another directory.

## Approval identity

A proposal is the four files `config.json`, `gates.json`, `plan.md` and
`scopes.json` in the run directory. Its identity is a SHA-256 over their digests,
in that lexicographic order, with bare filenames and LF line endings:

```bash
(
  set -euo pipefail
  cd "<local_state_dir>/<run-id>"
  digests="$(sha256sum config.json gates.json plan.md scopes.json)"
  test "$(printf '%s\n' "$digests" | grep -c .)" -eq 4
  printf '%s\n' "$digests" | sha256sum | awk '{print $1}'
)
```

It prints no hash and exits nonzero if the directory or any of the four files is
missing. Never use output from a failed run as an identity.

1. **Proposal snapshot.** Before showing a proposal to the human, compute its
   `proposal_hash` and copy the four files with their individual SHA-256 digests
   into `proposals/<proposal_hash>/`. Snapshots are immutable. Each planning
   revision is a new snapshot; never overwrite one already shown to the human.
2. **Approval.** The human approves one `proposal_hash` in an explicit message.
   The approved `proposal_hash` becomes the run's `approval_hash`.
3. **Approval record.** Write `approval.json` with `approval_hash`, the per-file
   SHA-256 map under `proposal_files`, `base_commit` and `base_tree` (the captured
   branch head and its tree), the human message reference under `human_message`
   and the timestamp under `approved_at`.
4. **Freeze.** From approval on, the four proposal files never change. Any change
   to them is a new proposal. Tier B amendments are recorded under `amendments/`,
   never by editing the frozen files.
5. **Issue map.** Gate 1 grants scoped GitHub Issue and Milestone write authority
   (see [issues](@/skills/planning/dreamwork/resources/manual/issues.md)). As each approved draft issue is created, record it in
   `run.json` and in the `issue_map` of `approval.json`, keyed by draft ID, with
   `number`, `id` (`#<number>`) and `url`, before creating the next one, so `resume`
   never creates duplicates. Already-existing selected issues map to themselves.
   Record a created milestone under `milestone` the same way.
6. **Run branch.** For a delivery run, create it at the approved base with no
   other commits: `git branch <run-branch> <base_commit>`. An audit has none.

Before every dispatch after Gate 1, the Architect recomputes the hash over the run
directory and compares it with `approval_hash`. A mismatch stops dispatch until
reconciled. Planning dispatches before Gate 1 have no `approval_hash`: a council
plan review's brief and receipt carry the reviewed `proposal_hash` in its place,
and a planning Researcher dispatched before any proposal exists is marked
`unapproved` in its brief and `null` in its receipt.

## Live state (`run.json`, version 4)

```json
{
  "version": 4,
  "run_id": "<run-id>",
  "kind": "delivery",
  "status": "running",
  "yolo": false,
  "approval_hash": "<64-hex-approval-hash>",
  "base_commit": "<40-hex-base-commit>",
  "source_checkout": "<absolute path, local only>",
  "git_common_dir": "<absolute path, local only>",
  "captured_branch": "<branch>",
  "run_branch": "dreamwork/<run-id>",
  "run_head": "<40-hex-commit>",
  "sweep_repair_round": 0,
  "sweep_council_round": 0,
  "milestone": { "number": 7, "title": "<title>", "url": "<url>" },
  "issues": {
    "issue-42": {
      "id": "#42",
      "number": 42,
      "url": "<url>",
      "key": "issue-42",
      "draft_id": null,
      "status": "implementing"
    }
  },
  "backends": {},
  "pr": null
}
```

- `version`: integer `4` (PR-as-UAT workflow revision: Gate 1 authorises autonomous
  landing and Draft-to-Ready PR delivery, and `--yolo` opts out of Gate 2). Runs
  started under `version: 3` stay under version 3 authority rules until explicitly
  migrated (see [migrating from version 3 records](#migrating-from-version-3-records)).
- `status` is one of `awaiting_approval`, `running`, `verifying`, `landed`,
  `pr_open`, `ci_pending`, `awaiting_merge`, `merged`, `completed`, `partial`,
  `paused` or `abandoned`.
- `yolo` is a boolean set from the `--yolo` invocation flag or an explicit human
  instruction. It survives `resume`, opts out of Gate 2 (human PR UAT) and
  authorises normal merge or GitHub auto-merge only, never `--admin`. Only a human
  message or a foreign-commit downgrade (see
  [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#foreign-commits)) sets it back to `false`.
- `sweep_repair_round` is a run-level counter starting at `0`, reserved before
  each Stage 5 `sweep_repair` dispatch and bounded by `workflow.max_repair_rounds`.
  `sweep_council_round` resets to `0` when each `sweep_repair_round` starts and
  tracks council rounds for behaviour-changing sweep repairs (bounded by
  `workflow.max_council_rounds`).
- `milestone` is `null` when the run has none.
- Each entry under `issues` is keyed by its issue key and also holds the stage,
  counters, candidate, reviewed, council-accepted and staged identities, T3 task
  IDs and links, worktree paths and heads, which target served each task, expected
  output paths, and after landing the landed commit and tree and the landing
  comment URL. Issue `status` is one of `queued`, `implementing`, `in_review`,
  `council`, `staged`, `parked`, `blocked_by_parked` or `landed`.
- `backends` is an optional per-run scheduling map keyed by backend name from
  `config.json` (default `{}` when omitted). Each entry records
  `{ "active_tasks": [{ "task_id", "issue_id", "role", "model" }], "last_loaded_model": "<normalized-model-or-null>" }`.
  Like every record here, `backends` is a scheduling hint rather than a blind lock:
  before dispatching onto a constrained backend and on `resume`, reconcile
  `active_tasks` against live T3 task state so finished or cancelled children never
  stall a backend. Because `run.json` is repo-local, separate Dreamwork runs in
  different repositories stay isolated.
- `pr` is `null` until PR delivery starts, then
  `{ number, url, base_branch, base_remote, base_sha, push_remote, head_branch,
  head_sha, status, draft, draft_ci_observed, watch_active, ci_repair_round,
  ci_council_round, flake_reruns }`, with `number` and `url` `null` until the PR
  exists. `base_remote` and `push_remote` are the resolved remotes for the base
  and head branches, and `base_sha` is the base commit last fetched and pinned
  (see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#opening-the-pr)). `pr.head_branch` is the
  branch the PR is opened from: the captured branch, or a feature branch when the
  captured branch equals `pr_base_branch`. `captured_branch` stays the landing
  destination; pushes, repairs and `resume` use `pr.head_branch`. `pr.status` is
  one of `open`, `ci_pending`, `changes_requested`, `ready`, `awaiting_merge`,
  `merged` or `closed`. `pr.draft` is a boolean: `true` while the PR is a Draft on
  GitHub, `false` once it is ready for review. `pr.draft_ci_observed` is a boolean
  recording whether the repository runs Draft-triggered CI checks on this PR, so
  Ready-stage repairs know whether to demote back to Draft before pushing.
  `pr.ci_council_round` tracks council rounds within the current Ready-stage
  `pr.ci_repair_round` pass (reset to `0` at the start of each new
  `pr.ci_repair_round`, bounded by `workflow.max_council_rounds`). `status` and
  `resume` use `pr.draft` and `pr.draft_ci_observed` to tell the draft stage from
  the ready stage across restarts (see
  [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#draft-stage)).

Append an event (timestamp, issue, transition, reason, revisions, evidence paths)
before replacing `run.json`, and replace it via a temporary file in the same
directory plus rename. Missing local state is uncertainty, not proof that nothing is
running: reconstruct from Git branches, worktrees, GitHub issue and PR state, and T3
task state before acting.

## Staging on the run branch

No worktree ever checks out the run branch; children use their own T3 branches and
the final sweep checkout resets its own branch. To stage an accepted candidate:

1. Confirm the candidate equals the commit the final council accepted (or its
   verified rebase, below, or a Stage 5 `sweep_repair` candidate accepted by a
   fresh Reviewer plus Council when product behaviour changed or a Tier B
   amendment applied), and that the current run-branch head is its ancestor:
   `git merge-base --is-ancestor <run-head> <candidate>`.
2. Move the branch with a compare-and-swap:
   `git update-ref refs/heads/<run-branch> <candidate> <run-head>`.
3. Record the staged commit and tree (and updated `run_head`) in `run.json` and
   the event log.

A verified rebase at landing may move the run branch to rewritten commits with the
same compare-and-swap form. The run branch is Dreamwork-owned and unpublished.

### Mechanical rebase

When an accepted candidate no longer descends from the run-branch head, the
Implementer rebases it onto that head. The Architect stages the rebased commit
without another Reviewer round only when all of these hold, and records the
evidence in the event log:

- the rebase reported no conflicts and nothing was resolved by hand;
- the candidate's changed paths are disjoint from those of every commit staged on
  the run branch since its old base (`git diff --name-only <old-base>..<run-head>`);
- the diff is byte-identical: the Architect compares
  `git diff <old-base>..<old-candidate>` with
  `git diff <run-head>..<rebased-candidate>` itself (for example by hashing both
  outputs).

The council's acceptance then carries over, and the Stage 5 final merged sweep
checks the combined tree. If any condition fails, a fresh Reviewer verifies the
rebased candidate and its conflict resolutions, and the council reviews it again
only if product behaviour changed.

## Receipts

Children write receipts using [receipt.example.json](receipt.example.json); the
[child contract](@/skills/planning/dreamwork/resources/manual/child-contract.md) gives their rules. The Architect checks before
consuming:

- known `version`, all template keys, a `role` of `researcher`, `implementer`,
  `reviewer`, `verifier` (run verification; dispatched via T3 `role: "test"`),
  `council` (seat under `extensions.seat`) or `architect` (evidence the Architect
  collected during recovery), and the role's allowed statuses:
  Implementer `ready_for_review`; Reviewer and council `accepted` or
  `changes_requested`; Researcher and run verification `completed`; any role may
  report `command_pending` or `blocked`;
- `issue_id` is the dispatched GitHub issue as `#<number>`, `run` (for Stage 5
  final merged sweep, `sweep_repair` or single-issue run verification), or `pr`
  for a PR delivery repair and its council review (with the affected issues under
  `extensions.affected_issues`), and `approval_hash` (the reviewed `proposal_hash`
  or `null` for planning dispatches before Gate 1), `base_commit`,
  `candidate_commit` and `candidate_tree` match the dispatch, with full hashes;
- paths are repository-relative for repository files and canonical
  `.agents/dreamwork/<run-id>/...` for local-state files, with no host absolute
  paths;
- `changed_paths` within the issue's scope, its declared boundaries (log each
  boundary addition from `extensions.scope_additions` as a Tier A decision) and
  approved Tier B additions; for `run` (`sweep_repair`), within the union of the
  staged issues' approved scopes and additions; for `pr`, within the PR-level
  repair scope (the union of the landed issues' approved scopes and their ratified
  Tier A and approved Tier B additions);
- for a `base_merge` or PR-level reconcile candidate, scope applies to
  Dreamwork's own edits and conflict resolutions, not to what the base imported.
  First verify the imported base revision: it equals the pinned `pr.base_sha`
  (`extensions.imported_base`), the merge candidate's second parent is that
  commit, and a rebased candidate descends from it. Then, for each path that
  differs between the old PR head and the candidate, the path is an upstream
  import, allowed outside the scope, when its content in the candidate equals
  `pr.base_sha` (`git diff --quiet <pr.base_sha> <candidate> -- <path>`). Every
  other changed path must lie within the PR-level repair scope;
- every required gate assigned to the receipt's role (its `run_by` in
  `gates.json`, plus any gate the brief adds, such as `final`-tier gates in
  `ci_repair`) present with reliable exit evidence on the matching revision, and
  the artifact hashes matching the files;
- services torn down, and a clean worktree where gates require it.

Consume a receipt once. Preserve stale or duplicate receipts but never advance state
from them. A ready or accepted handoff with any missing piece goes to handoff
recovery.

## Counters and findings

Per issue, starting at zero and never reset: `repair_round` (every product repair,
including council-driven and non-mechanical reconciliation),
`extension_granted`, `review_round`, `council_round` and
`infrastructure_recovery_attempts`. Stage 5 final merged sweep repairs keep run-level `sweep_repair_round` (starting
at zero, never reset, reserved before each initial `sweep_repair` and every
Reviewer-driven retry of a sweep repair, bounded by `workflow.max_repair_rounds`)
and `sweep_council_round` (reset to zero at the start of each `sweep_repair_round`,
bounded by `workflow.max_council_rounds` for behaviour-changing sweep repairs);
exhaustion pauses the run before landing. PR delivery keeps its own
`pr.ci_repair_round` (reserved before each PR repair pass and every
Reviewer-driven retry of a PR repair, bounded by `workflow.max_repair_rounds`),
`pr.ci_council_round` (reset to zero when each new `pr.ci_repair_round` starts,
bounded by `workflow.max_council_rounds` for Ready-stage or behaviour-changing
Draft-stage PR council reviews within that pass), and `pr.flake_reruns` (bounded
by `workflow.max_infrastructure_recovery_attempts`). Reserve every counter in
`run.json` before the dispatch that consumes it.

Finding IDs are prefixed by source and stable across rounds: `R01` from Reviewers,
`C01` from the council (merged duplicates keep every source seat), `U01` from
human PR UAT feedback. Qualify them as `<issue-id>/<run-id>/C01` (for example
`#42/<run-id>/C01`) in run records. Dispositions: `open`, `fix_proposed`
(Implementer), `disputed` (Implementer), `verified_fixed`, `withdrawn`,
`escalated_to_council`, `escalated_to_human`. Only the raising role, the council
dispute rule, or the human for `U` findings and escalations can set
`verified_fixed` or `withdrawn`.

## Handoff recovery

A terminal provider event is not a finished handoff. If receipts are missing or a
required command is still pending:

1. Record `handoff_incomplete` locally and reconcile actual task and command state
   once.
2. Reserve an infrastructure recovery attempt, then continue the original child
   with `t3_thread_send` to collect its command result and write the receipt.
3. If that fails again, reserve another attempt and either collect the result
   yourself with a supported foreground wait (recording the takeover) or, after
   confirming the writer stopped, dispatch a replacement.

The Architect may collect evidence but never grants acceptance. Never repeat a check
until you know whether the first run finished.

## Infrastructure recovery

Infrastructure failures are quota and rate limits, provider outages, harness
crashes, and evidenced host OOM or wedged services. Product defects, compile errors
and test failures are not, even if a retry might pass. When unsure, treat it as a
product failure.

1. Reconcile task state. Stop the writer (`task_cancel`) and any product-writing
   subprocesses, and confirm they stopped. Never run two writers on one issue.
2. Reserve an attempt from the issue's counter (the run counter for audits and
   planning tasks).
3. Preserve work. Implementers commit at milestones, so a replacement can usually
   start from the last commit on the old branch. Capture uncommitted changes as a
   binary staged patch, a binary unstaged patch and an archive of untracked files,
   with path and SHA-256 inventory in local state. Keep originals until restoration
   is verified by comparing hashes.
4. Continue the same thread when the same target is healthy. Otherwise dispatch a
   new `delegate_task` with the next fallback target after evaluating `backends`
   against that fallback target (queueing it if its matched backend is busy with
   another model or at `max_concurrent`); the new child resets its fresh worktree
   to the preserved commit and restores the snapshot before working.
5. When the counter is exhausted, park the issue (autonomy manual).

Interrupted repair rounds stay consumed. Recovery that only collects evidence
consumes no repair round. If a late continuation delivers the original receipts
after recovery, compare candidate, exit codes and log hashes, keep both, and consume
one.

## Durable summaries

At landing nothing is copied into Git. Instead:

- Update `run.json` with each landed issue's commit, tree and landing comment URL,
  and set the run status to `landed`, then follow the final run status rule below.
- Post one concise landing summary comment per landed GitHub issue: landed commit,
  what changed, and verification status.
- When a PR is requested, its description carries the Dreamwork PR summary:
  `Closes #<number>` for landed issues, per-issue summary, council score tables,
  final gate results, repair, recovery and fallback counts, and key Tier A and B
  decisions, all drawn from local state.

Never publish raw logs, machine paths, process handles or secrets.

### Final run status

- After landing, the run status is `landed`.
- Under the default `closing_policy: pr_merge`, landing continues immediately into
  PR delivery, moving through `pr_open`, `ci_pending`, `awaiting_merge` (Gate 2:
  human PR UAT) and `merged` (see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md)).
- An audit has no landing or PR: it ends `completed` once the report is delivered
  at Gate 2 and any follow-up issues the human approved are created (see
  [sweep and landing](@/skills/planning/dreamwork/resources/manual/uat.md#audits)).
- A delivery run ends after the PR merges, or under
  `closing_policy: close_on_landing` once Gate 2 human acceptance is recorded (or
  under explicit `--yolo` with zero unresolved checkboxes) and the landed issues
  are closed. In every case it ends `completed` when every selected issue landed,
  or `partial` when only an approved subset landed and parked or excluded issues
  remain.

## Retention

Keep the initiating checkout and `<local_state_dir>/<run-id>/` until the run
reaches a terminal status (`completed`, `partial` or `abandoned`), or the human
explicitly ends delivery and accepts losing recovery. Publishing the landing
comments or the PR summary is not enough: delivery may still need the records.
After that, offer cleanup; delete local state only when the human agrees. A run
the human abandons keeps its local state until the human says otherwise. GitHub
issues and milestones are never deleted to tidy up a run.

T3 Code settles a thread when its linked PR merges, so that offer may never run in
the old thread. The next run's planning therefore starts with a sweep: it lists the
run branches, temporary worktrees and run directories of terminal runs, never of an
active, paused, awaiting-merge or competing run, and offers the human one-step
cleanup before creating new run state.

## Migrating from version 3 records

Version 3 `run.json` records were approved under the legacy pre-PR local UAT
contract: Gate 1 withheld `git push`, landing and PR authority until local Gate 2
UAT, and `yolo: true` still required human UAT before landing.

- On `resume` of a `version: 3` run, never silently apply version 4's expanded
  Gate 1 authority, auto-land, push, open a PR, or treat legacy `yolo: true` as a
  Gate 2 UAT waiver, and never silently translate `status: awaiting_uat`.
- Pause and ask the human for explicit migration approval: either finish the
  in-flight run under its approved version 3 human-confirmation boundaries (ask
  before landing, pushing, PR creation and closing), or explicitly authorise
  upgrading `run.json` to `version: 4` (recording the human approval in the
  decision log, adding `sweep_repair_round: 0`, `sweep_council_round: 0`,
  `pr.draft_ci_observed` and `pr.ci_council_round: 0` where applicable, and
  explicitly reconfirming whether `yolo` should opt out of Gate 2).

## Migrating from version 2 records

Version 2 runs (legacy, removed) committed records to a tracked directory, used
proposal, approval and landing commits, and wrote receipts with `approval_commit`.

- An in-flight version 2 run finishes under the version 2 manuals it started with.
  Resuming it with this skill needs an explicit migration approved by the human:
  copy its records into `<local_state_dir>/<run-id>/`, compute `approval_hash` over
  the approved proposal files, keep the legacy approval commit in `approval.json`
  under `legacy_approval_commit`, and map its issues to GitHub issues before any
  dispatch.
- A legacy `AGENTS.md` that names a tracked run records directory needs that fact
  removed or replaced by the local state fact (see the
  [project contract](@/skills/planning/dreamwork/resources/manual/project-contract.md)). Already-committed records stay as
  history; remove them only if the human asks.

