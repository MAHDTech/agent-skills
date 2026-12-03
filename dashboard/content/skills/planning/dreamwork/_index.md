+++
title = "dreamwork"
description = "Plan GitHub Issues or a Milestone with the human, implement and review them autonomously in T3 Code worktrees, then deliver through UAT and a pull request. Use only when the user explicitly requests Dreamwork in T3 Code."
sort_by = "title"
template = "skill.html"
[extra]
skill = true
category = "planning"
mermaid = false
+++


# Dreamwork

**Invocation:** Start only when the user explicitly requests this workflow.

Dreamwork requires the T3 Code host and its thread, worktree and orchestration tools.
If they are unavailable, say so and stop.

Dreamwork is a T3 Code procedure built from skill instructions, Markdown and JSON.
There are no scripts, daemons, schedulers or extra MCP servers. Discussing,
configuring or editing this skill does not start a run.

It is project-agnostic. Every project fact (gates, services, commit rules, labels,
pull request settings, UAT launch) comes from the repository's `AGENTS.md` and the
documents it references, resolved through the
[project contract](@/skills/planning/dreamwork/resources/manual/project-contract.md). Never carry a default
toolchain or folder layout from another project. The issue tracker is always GitHub
Issues on the repository's GitHub remote; see [issues](@/skills/planning/dreamwork/resources/manual/issues.md).

## Shape of a run

```text
Plan (GitHub Issues, Milestone, blockedBy) ──► council plan review
  ──► HUMAN GATE 1: approve the proposal (approval_hash)
  ──► scoped GitHub Issue/Milestone writes; run branch at base_commit
  ──► per issue (parallel along the dependency graph):
        implement ─► reviewer ⇄ repair ─► final council ⇄ repair ─► stage on run branch
  ──► run verification + UAT packet ──► HUMAN GATE 2: UAT
  ──► land on captured branch + landing comments (or repair UAT findings ─► UAT again)
  ──► PR delivery (when asked, or --yolo): open as Draft ─► draft CI green (repairs stay Draft)
        ─► mark ready ─► wait for CI and review bots ─► one batched repair push, threads resolved
        ─► human merges (or --yolo merge or auto-merge, never --admin)
```

The human is the bottleneck. Between the two gates the run never waits for them:
decisions inside approved authority are made and logged, everything else parks the
affected issue and goes into the UAT packet while independent work continues. See
[autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md).

## Requests

Accept natural language and `plan <goal or selector>`, `resume <run-id>`,
`status [run-id]`, `uat [run-id]` and `stop <run-id>`. With no actionable goal,
report status.

A selector is one or more GitHub issues (`#42`, or a parent tracking issue whose
sub-issues form the run), a milestone (`milestone "<name>"`), labels (`label <name>`;
several mean their intersection), or a fresh goal that becomes draft issues. Adding
`--yolo` sets `yolo: true` in `run.json`: after UAT, Dreamwork opens the pull
request and merges it normally or with GitHub auto-merge once CI and review bots
are green, never with `--admin` (see
[merge policy](@/skills/planning/dreamwork/resources/manual/pull-request.md#merge-policy)).

```text
$dreamwork plan #42
$dreamwork plan #42 #43 #57
$dreamwork plan milestone "Reconnect hardening"
$dreamwork plan label mvp
$dreamwork plan reconnect handling --yolo
$dreamwork audit the codebase for security problems; report only
$dreamwork uat reconnect-handling-20261109-01
```

Read manuals when their stage starts, not all up front:

| Manual                                                   | Read before                                                                |
| -------------------------------------------------------- | -------------------------------------------------------------------------- |
| [configuration](@/skills/planning/dreamwork/resources/manual/configuration.md)       | resolving role targets, or first-run onboarding when no config file exists |
| [project contract](@/skills/planning/dreamwork/resources/manual/project-contract.md) | planning; it lists the facts to resolve from `AGENTS.md`                   |
| [issues](@/skills/planning/dreamwork/resources/manual/issues.md)                     | selecting, drafting or writing GitHub issues, milestones and labels        |
| [autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md)                 | approval, and any mid-run decision                                         |
| [council](@/skills/planning/dreamwork/resources/manual/council.md)                   | plan review, final review or amendment review                              |
| [verification](@/skills/planning/dreamwork/resources/manual/verification.md)         | writing the gate plan                                                      |
| [records](@/skills/planning/dreamwork/resources/manual/records.md)                   | writing or reconciling run state in local state                            |
| [role briefs](@/skills/planning/dreamwork/resources/manual/role-briefs.md)           | any delegation                                                             |
| [UAT and landing](@/skills/planning/dreamwork/resources/manual/uat.md)               | building the UAT packet or landing                                         |
| [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md)         | PR delivery after landing: CI gating, review-bot threads and merge policy  |

Children receive the [child contract](@/skills/planning/dreamwork/resources/manual/child-contract.md) and their
brief, not these Architect manuals.

## Roles

- **Architect**: the active session. Owns plan, local records, every GitHub write,
  dispatch, Tier A/B amendments, run branch, UAT coordination, landing and PR
  delivery. Never accepts its own work, never closes a finding, never edits product
  code.
- **Researcher**: read-only investigation with distinct scopes; may run in parallel.
- **Implementer**: one writer per issue in its own T3 worktree. Owns code, tests and
  required product docs, and responds to findings. Also fixes CI failures and
  verified review-bot findings on the PR (`ci_repair` mode).
- **Reviewer**: one fresh delegate per repair round. Runs the gates on the exact
  candidate in its own worktree and owns its findings. Also runs run verification.
- **Council**: two or three seats on different model families. Reviews the plan
  before Gate 1, each issue's reviewer-accepted candidate before staging, and Tier B
  amendments. Read-only.

Children never spawn agents, merge, push, publish or open PRs, and stay read-only
on GitHub issues, milestones and pull requests.

## Invariants

- Exactly two human gates: plan approval and UAT. Nothing reaches the captured
  branch before UAT approval. Gate 1 approval grants scoped GitHub Issue and
  Milestone writes for the approved selection, and never `git push`, PR creation,
  merging or publication. PR merge approval is delivery, not a third gate.
- Run records never enter Git. Plans, snapshots, receipts, decisions and logs stay
  in git-ignored local state (`.agents/dreamwork/<run-id>/` by default). The
  captured branch only ever receives reviewed product commits. Durable summaries go
  to GitHub: one landing summary comment per issue and the Dreamwork PR summary.
- Between gates, never block on the human. Park and continue (autonomy manual).
  Only out-of-authority decisions or human-only inputs (secrets, physical actions,
  taste) need them, and those wait for the UAT packet. When every remaining issue
  is parked, the run goes straight to the UAT packet. Stay quiet on GitHub mid-run.
- Never merge with pending or failing checks or unresolved review-bot threads.
  Never use `--admin`, bypass branch protection or dismiss reviews, even with
  `--yolo`.
- Fallback targets come only from the approved config snapshot. Never improvise a
  provider, model or option.
- Only the role that raised a finding (or the council, under its dispute rule)
  withdraws or verifies it. The human decides findings escalated to UAT.
- Product edits invalidate review. A changed candidate needs fresh review.
- One Architect per run. Competing Dreamwork runs targeting the same captured
  branch block execution until reconciled.

## 1. Plan (interactive)

1. Resolve configuration, running the onboarding wizard when no config file exists,
   and call `orchestrator_capabilities` once per thread (again only after an error).
   Validate every configured target, including fallbacks; mark unavailable ones in
   the plan. Do not validate the Architect. A catalog listing does not prove the
   account's entitlements or quota, so offer an optional read-only live ping of
   the role targets and council seats during onboarding, and optionally again
   before Gate 1 (configuration manual).
2. Check the GitHub entry preconditions (GitHub remote, authenticated `gh`, T3 issue
   tools); stop and report the fix if one fails (issues manual). Resolve the project
   contract from `AGENTS.md`. Ask only about missing or conflicting facts, one at a
   time with a recommendation, and offer the exact `AGENTS.md` text that would
   settle them.
3. **Clean up before you start.** T3 Code settles a thread when its linked PR
   merges, so an earlier run's post-merge cleanup may never have run. Before
   creating any run state, list leftover run branches (`dreamwork/<run-id>` by
   default), temporary worktrees and `<local_state_dir>/<run-id>/` directories of
   earlier runs whose status is terminal (`completed`, `partial` or `abandoned`).
   Never include an active, paused or awaiting-UAT run, or one competing for the
   current branch. A run whose records stop short of terminal although GitHub
   shows its PR merged is not swept; offer `resume <run-id>` to finish its closure
   first. Orphan run branches or worktrees with no readable run status are never
   swept automatically: list them separately and leave them untouched unless the
   human confirms each one. Offer the human one-step cleanup of the list and delete only on their yes
   (records manual, retention).
4. Capture the initiating checkout, repository identity, branch ref and full HEAD
   as `base_commit`. That branch is the landing destination. Never infer a default
   or upstream branch. A detached checkout needs an explicit destination.
5. Establish outcome, kind (`delivery` or `audit`), constraints, non-goals and
   acceptance. Resolve the selection on GitHub (issues, milestone, labels or a
   parent's sub-issues) with its native `blockedBy` dependencies and `### Dependencies`
   body sections, and confirm any informal `Blocked by #N` links with the human. A
   fresh goal gets draft issues (and a draft milestone per phase if needed) in the
   local `plan.md`. Nothing is written to GitHub before Gate 1.
6. Investigate directly or with Researchers in parallel. Pin evidence to revisions;
   separate facts, inference and gaps.
7. Write the plan in local state: goal, research, ordered issues with dependencies,
   acceptance, per-issue scope (initial paths plus declared boundaries for
   autonomous growth), gate plan and preflight inventory, automation of human-only
   checks, UAT checklist per issue, and the run branch name. Walk each user journey
   end to end (entry, exit, adjacent destinations, every adapter or transport) when
   deriving scope. Flag issues too broad for one review cycle and propose a split.
8. Give every leaf issue a GUARDS-compatible body (issues manual, issue body
   shape): `### Files` for existing paths it modifies, `### Owns` for paths it
   creates, and `### Dependencies` mirroring its `blockedBy` links, so the
   milestone can also run through `plugin-agy-guards` without triage. Existing
   selected issues get a planned body edit; never invent a path to fill a section.

Planning may read a dirty checkout. Execution needs a clean one. Never stash or
commit unrelated edits.

## 2. Council plan review

Snapshot the proposal under `proposals/<proposal_hash>/` (records manual) and
dispatch the council on it. Fix blocking findings and repeat while the human is
present; each revision is a new snapshot. Show the human the score table, open
disagreements and anything you declined as scope creep.

## 3. Gate 1: approval

Present the `proposal_hash`, the issue list and order (existing `#<number>` issues
and drafts), the milestone, scope boundaries, gates, standing authority (autonomy
manual), effective config with fallbacks, and the expected UAT checklist. Approval
must be an explicit human message naming or clearly accepting that proposal;
invocation alone is not approval.

The approved `proposal_hash` becomes the run's `approval_hash`. Write
`approval.json`, freeze the four proposal files, and, for a delivery run, create
the run branch at `base_commit` with no other commits (records manual). An audit
creates no run branch. Then use the scoped GitHub write authority: create the
approved milestone, then the draft issues one at a time in dependency order, each
already assigned to its milestone, recording each number in `run.json` before
creating the next. Set labels and `blockedBy` links, keep each issue's
`### Dependencies` section equal to its `blockedBy` links, write the planned scope
sections into existing issues, apply `active_label`, and link the issues to the
thread (issues manual). Create no tracking or `guards-epic` issue for a milestone
unless the human asked for one. An audit's proposed follow-up issues are not
created here; they wait for UAT approval (UAT manual).

When the run has a milestone, end the write summary with the GUARDS handoff
(issues manual), then continue without the human:

```text
/guards-run-milestone <milestone-number> --yolo --merge        interactive (TARS)
agy-guards factory . --milestone <milestone-number> --merge    unattended factory
/guards-triage-backlog --milestone <milestone-number>          only if an issue has no ### Files
```

## 4. Execute each issue

Dispatch issues whose dependencies are staged, up to `workflow.max_parallel_issues`.

1. **Implement.** `delegate_task`, role `implementation`, `isolation: "worktree"`.
   The brief carries the GitHub issue, its acceptance criteria, the `approval_hash`,
   `base_commit` and absolute local-state paths. The child resets its fresh checkout
   to the task base (current run-branch head), runs preflight, implements within
   scope, commits at milestones, runs the gates its brief names and captures UAT
   evidence such as screenshots.
2. **Validate the handoff.** Check the receipt against the child contract: exact
   commit/tree, changed paths within scope, every required gate assigned to that
   role (`run_by`) with reliable exit evidence, clean worktree, services stopped. A terminal provider event is not a
   finished handoff; incomplete handoffs go to recovery (records manual).
3. **Review loop.** Fresh Reviewer per round (round 0 first) in its own worktree on
   the exact candidate. On `changes_requested`, increment the repair round, send
   findings to the Implementer (continue its thread with `t3_thread_send` once its
   previous turn stopped), validate, and dispatch a new Reviewer. A finding disputed
   in two consecutive rounds goes to the council.
4. **Final council.** When the Reviewer accepts, dispatch the council on that exact
   candidate with the Reviewer's gate evidence, screenshots, disputes and Tier A
   amendments to ratify. Blocking findings go back through repair and a Reviewer fix
   check, then a new council round, up to `workflow.max_council_rounds`.
5. **Stage.** If the accepted candidate descends from the current run-branch head,
   fast-forward the run branch to it (records manual). Otherwise the Implementer
   rebases onto the run-branch head. A mechanical rebase (no conflicts, changed
   paths disjoint from every commit staged since the old base, and a byte-identical
   diff) is staged once the Architect verifies byte-identity itself, without
   another Reviewer round; Stage 5 run verification covers the combined tree. Any
   other rebase needs a fresh Reviewer on the rebased candidate and its conflict
   resolutions, and council re-review only if the reconciliation changed product
   behaviour (records manual, mechanical rebase).

Non-convergence (repair budget exhausted after any extension, council rounds
exhausted, infrastructure budget exhausted) parks the issue with full evidence and
marks its dependents `blocked_by_parked`. Parking changes only GitHub labels, never
comments (issues manual). Independent issues continue.

For audits, Researchers write the report, the Reviewer checks it against the plan's
coverage and acceptance, and the final council reviews it. No implementation is
dispatched and audit findings are reported, not fixed.

## 5. Run verification and the UAT packet

When every issue is staged or parked, dispatch the Reviewer target in a fresh
worktree to run the plan's final gates at the run-branch head. That worktree becomes
the UAT checkout. For an audit, run verification checks the accepted report at
`base_commit` instead, with no run branch and no delivery-branch writes. Build the
UAT packet in local state and notify the human (UAT manual). Stop owned services
before ending the turn.

## 6. Gate 2: UAT

When the human returns (`uat`), start the UAT environment from the UAT checkout per
the project contract, walk them through the packet, record each verdict and
decision verbatim with its message reference, then tear the environment down.
UAT findings go back through the Implementer and a Reviewer, then a new packet. On
approval, unless `run.json` already has `yolo: true`, ask whether to continue with
PR delivery after landing and record the answer.

## 7. Land

Only after explicit UAT approval: verify the source checkout is still on the
captured branch and clean, reconcile any source advance through a reviewed rebase,
and fast-forward. Landing adds no commit of its own. For each landed issue, remove
`active_label`, check off verified acceptance-criteria Markdown checkboxes in its
GitHub body (never ticking unverified items, and flagging any remaining unchecked
box before closing), post one landing summary comment, and apply the
`closing_policy`: `pr_merge` (default) leaves the issue open for the PR's
`Closes #N`, and `close_on_landing` closes it now (UAT manual).

## 8. Deliver the pull request

Only when the human asks for it after UAT, or `run.json` has `yolo: true`:

1. Resolve the base and push remotes, fetch and pin the base, and pin the
   verified head. Push that exact head of `pr.head_branch` (normally the captured
   branch) after the human authorises any commits outside the run's reviewed
   work, and open a PR against `pr_base_branch` whose body is
   the Dreamwork PR summary: `Closes #N` for landed issues, per-issue summary, final
   gate results, council score tables, repair and fallback counts, and key Tier A
   and B decisions. Open it as a Draft unless the project sets
   `pr_draft_first: false` or the repository rejects Draft pull requests. Record
   `pr` in `run.json`, including `draft`.
2. While it is a Draft, wait for the draft-triggered checks. Real failures go
   through the Implementer in `ci_repair` mode and a fresh Reviewer, and are pushed
   to the Draft, so review bots never review a broken build. Promote at once only
   when the workflow triggers show no check is expected on the Draft head; one
   empty read is not proof.
3. When draft CI is green, mark the PR ready for review and record
   `pr.draft: false`. Wait until both the ready-stage checks and every
   `required_review_bots` login have settled on the current head.
4. Batch every verified CI failure and every verified Copilot or other review-bot
   finding into one `ci_repair` pass that runs all local gates, then push once and
   reply to each fixed thread with the commit SHA. Decline false positives with
   evidence and no push. A ready-stage CI failure that draft CI can verify converts
   the PR back to Draft before the push. Never resolve a thread without a reply,
   and never touch human reviewer threads without human direction.
5. Before declaring the PR ready, re-verify that every landed issue linked by
   `Closes #N` has zero unresolved task-list checkboxes. By default, notify the
   human to approve and merge. With `yolo: true`, perform a fresh normal merge
   guarded by the verified head SHA, using GitHub auto-merge only when branch
   protection enforces the full readiness policy on any head, never `--admin`.

See the [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md) manual.

## Status, resume and stop

- Follow T3's returned `next`. When a completion will wake the thread, end the
  turn. Never poll, sleep, schedule loops or add ad-hoc watchers. The one exception
  is T3 Code's native `watch_pull_request` during PR delivery (stage 8), which the
  [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md) manual requires.
- `status` is read-only: reconcile local state with Git, GitHub and T3, then report
  each issue's stage, candidate, repair and recovery budgets, open findings, parked
  reasons, child links, recent child progress lines, any PR's checks and threads,
  and the next action. It never writes to GitHub, pushes or merges. Silence never
  proves completion; an empty task list never proves nothing is running.
- `resume` reconciles records, local handles, Git, GitHub issues and any PR, and
  provider state before any dispatch. Consume each receipt once. Missing local data
  means reconstruction, not replaying ambiguous side effects.
- `stop` cancels active children with `task_cancel`, stops owned services,
  preserves worktrees, branches and evidence, and marks the run paused. During PR
  delivery it first disables any armed auto-merge (`gh pr merge <n> --disable-auto`)
  and unwatches the PR. Resuming needs an explicit request, and fresh readiness
  checks on the current head before any merge or auto-merge is armed again.
- Request secrets with the host's secret-request tool, never chat or files. Store
  no secrets in records.

