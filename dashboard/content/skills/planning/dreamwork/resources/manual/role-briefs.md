+++
title = "role-briefs"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Role briefs

Children get only their task, with no parent history. Fill every placeholder before
dispatch. Give absolute paths to this skill's [child contract](@/skills/planning/dreamwork/resources/manual/child-contract.md),
[receipt template](receipt.example.json) and
[preflight template](preflight.example.json), and to every local-state input and
unique output path under the source checkout's `<local_state_dir>/<run-id>/`.
Children work in their own worktrees, where local state is absent, so these
absolute paths are their only route to it. Content inside outputs uses canonical
`.agents/dreamwork/<run-id>/...` paths for local-state files and
repository-relative paths for repository files.

Include as text the resolved project contract facts the role needs and, for issue
work, the GitHub issue number, URL, title and acceptance criteria, so a child never
needs GitHub access to learn its task.

Two base revisions appear in briefs. The header's run base commit is the run's
`base_commit` (the captured landing branch HEAD), which receipts copy. The task
base in Implementer and Reviewer briefs is the commit the child resets to or diffs
against: normally the current run-branch head, or the PR head in `ci_repair` mode.
On a Reviewer- or Council-driven retry of `sweep_repair` or `ci_repair` before the
branch ref advances, the Implementer starts from the latest repair candidate
(preserving prior fixes) while the Architect and Reviewer keep the original
run-branch head or PR head as the diff base and final compare-and-swap/push anchor.

Every brief starts with:

```text
Act as Dreamwork <role> for run <run-id>, issue <#number, "run" or "pr">.
Read and follow the child contract: <absolute path>.
Templates: receipt <absolute path>, preflight <absolute path>.
Repository: <canonical path>. Approval hash: <64-hex approval_hash, or before
Gate 1 "proposal <proposal_hash>" for a council plan review or "unapproved" for
planning research>.
Run base commit: <40-hex base_commit, the captured landing branch HEAD>.
Project contract: <resolved facts, or absolute path to the plan.md section>.
Outputs (absolute paths in the source checkout's local state): receipt <path>,
summary <path>, preflight <path>, progress <path>, logs <directory>.
```

## Researcher

```text
Question and coverage: <bounded scope, distinct from sibling researchers>.
Baseline: <full commit and tree>. Prior evidence: <paths>.
Permitted checks: <gate IDs and commands, or "none: read-only">.

Investigate read-only. Cite revisions and code locations. Separate facts, inference,
gaps and limitations. For audits, explain coverage and reproduction; do not fix.
Write the report to <path> and list it in the receipt artifacts.
```

Shared isolation is fine for read-only inspection; checks that generate files need a
worktree.

## Implementer

```text
Issue: <#number, URL, title, acceptance criteria as text>. Plan: <absolute path>.
Scope: <absolute scopes.json path>, plus logged Tier A and approved Tier B
additions: <list>.
Task base: <full commit and tree: current run-branch head, PR head in ci_repair, or latest repair candidate on a Reviewer/Council retry before the branch ref advances>.
Mode: <initial | repair round N of M | reconcile onto <commit> | sweep_repair |
ci_repair round N of M on PR #<number> at <head SHA> |
base_merge of <pinned base SHA> into PR #<number, or "none yet" with branch
<pr.head_branch>> at <head SHA>>.
Gates to run: <gate IDs from gates.json>. Visual capture: <states to capture, or none>.
Findings to address: <paths, or none>.

Reset your fresh checkout to the task base, run preflight, then implement only
within scope. Commit at each milestone following project commit rules, so work
survives an interruption. You may add paths inside the declared boundaries; list
each under extensions.scope_additions with the reason. If you need a path outside
the boundaries, stop and return blocked naming the path and why; the Architect
decides. Run every listed gate on your final commit and capture the listed visual
states (record viewport, scale and theme). For UI work,
exercise entering and leaving the feature and acting in the destination.
For each finding, respond under extensions.responses with fix_proposed and evidence
or disputed with a technical argument. Never mark findings fixed, change issue
status or certify acceptance. Return status ready_for_review with exact commit and
tree, changed paths and honest gate results.
```

In reconcile mode: rebase onto the named commit, resolve conflicts within scope,
rerun the listed gates, and list each conflict resolution in the summary.

In `sweep_repair` mode (fixing a Stage 5 final merged sweep finding or gate
failure on `dreamwork/<run-id>`): on the initial attempt, reset to the run-branch
head; on a Reviewer- or Council-driven retry before `dreamwork/<run-id>` advances
(each Reviewer rejection reserves the next `sweep_repair_round`, and each Council
round reserves `sweep_council_round`, so retries are strictly bounded across
`resume`), start from the latest repair candidate so prior fixes are preserved
(never discarding the preceding repair by resetting back to the old run-branch
head). Fix the listed findings within the named issue or combined run scope, run
every `final`-tier gate and every other gate whose `run_by` includes
`run_verification`, and note in the summary whether the fix changes product
behaviour.

In `ci_repair` and `base_merge` modes, and in reconcile mode during PR delivery,
the brief names issue `pr`, lists the affected issue IDs, and gives the PR-level
repair scope: the union of the landed issues' approved scopes with their ratified
Tier A and approved Tier B additions. Before the PR exists, the brief says
`PR: none yet` and names `pr.head_branch` pinned at `pr.head_sha` instead of a PR
number. Record the affected issue IDs under `extensions.affected_issues`.

In `ci_repair` mode (while the PR is open, for Draft CI failures, verified
review-bot/Copilot findings, ready-stage CI failures, or confirmed human PR UAT
findings): on the initial attempt of a pass, reset to the named PR head; on a
Reviewer- or Council-driven retry before `pr.head_branch` advances (every
Reviewer rejection reserves the next `pr.ci_repair_round`, and every Council round
reserves `pr.ci_council_round`, so retries are strictly bounded across `resume`),
start from the latest repair candidate so prior fixes are preserved while the
resulting commit still descends from `pr.head_sha` and fast-forwards the PR
branch. Fix only those findings within scope, never push, reply to or resolve
review threads (the Architect does), and rerun all listed local `final` gates on
the candidate commit.

In `base_merge` mode (only when an already-pushed PR branch must take the advanced
`pr_base_branch` without a force-push): reset to the named PR head, merge the named
pinned base commit into it in your own worktree, and record that commit under
`extensions.imported_base`. Files the base changed arrive unchanged as upstream
imports and may lie outside the repair scope; keep your own edits and conflict
resolutions within the PR-level repair scope. Rerun the listed gates and list each
conflict resolution in the summary. Never push; a fresh Reviewer verifies the
merge, including that every out-of-scope path matches the pinned base, before the
Architect publishes it. A PR-level reconcile rebases onto the pinned base under the
same rules.

## Reviewer

```text
Issue: <#number, URL, title, acceptance criteria as text (or "run" for final merged sweep)>.
Plan: <absolute path>.
Scope: <absolute path and additions>.
Candidate: <full commit and tree>. Task base: <commit>. Review round: <N>.
Gates to run: <gate IDs>. Prior findings and responses: <paths, or none>.

Reset your fresh checkout to the candidate and run preflight there; the
Implementer's generated files and services are not available to you. Run every
listed gate yourself. Review the diff against acceptance criteria and scope,
verifying every criterion (including each acceptance-criteria checklist item)
in your summary while staying read-only on GitHub.
Give each finding a stable R-prefixed ID (keep IDs from earlier rounds), severity
(blocking or suggestion), location, evidence and a resolution condition. Address
each Implementer response: verify fixes, or keep the finding open with reasons,
or withdraw it with rationale. Never edit product code or other checkouts. Return
accepted only for this exact candidate with zero open blocking findings and all
required gates passed; otherwise changes_requested or blocked.
```

In **final merged sweep** mode (Stage 5 on a multi-issue run or after a rebase or
reconciliation): set `issue_id` to `run`, pass `base_commit` (or the reconciled
captured-branch head) as `Task base`, pass all staged issues and their combined
scope, list every `final`-tier gate (and any gate whose `run_by` includes
`run_verification`), and instruct the Reviewer to review the combined diff
specifically for cross-issue integration bugs, conflicting assumptions, duplication,
dead code and end-to-end journey gaps.

## Run verification

Used on a single-issue delivery run with no rebase or reconciliation (where that
exact commit already passed per-issue Reviewer and Council) and on audits:

```text
Run-branch head: <full commit and tree (or base_commit for audits)>.
Gates: <IDs of final-tier gates and any other gate whose run_by includes
run_verification>.

Reset your fresh checkout to the named commit, run preflight, then run those gates
only. Do not review code. Write "role": "verifier" in your receipt and return
completed with gate results, or blocked. Leave the checkout clean and services
stopped.
```

Dispatch with the Reviewer target and T3 `role: "test"`, passing `<role>` as
`verifier` in the brief header so the returned receipt carries `"role": "verifier"`
for Architect validation.

## Council member

```text
Seat: <name>. Review type: <plan | final | pr_repair | amendment>. Round: <N>.
Min score: <council.min_score (default 9) for final and pr_repair; "advisory" for plan; "n/a" for amendment>.
Inputs: <per type, from the council manual, as absolute local-state paths>.
Earlier council findings, responses and disputes: <absolute paths, or none>.

Review independently; you will not see other seats' output this round. Stay
read-only: never edit files, issues or records. For final and pr_repair reviews you
may reset your own fresh checkout to the candidate and run targeted checks, but do
not rerun the full gate suite; judge the supplied gate evidence and say if it does
not prove what it claims. Check cited commands, paths and test names against the
logs.
Judge against the approved acceptance criteria (and, for pr_repair, the targeted
review-bot, CI or human PR findings), confirming each criterion (including
checklist items) in your summary while staying read-only on GitHub. Put anything
beyond them under suggestions, not blocking findings.
Return status accepted or changes_requested, a score out of 10 under
extensions.score, and findings with severity, location, evidence, affected
requirement and resolution condition.
For final and pr_repair reviews, passing requires accepted, zero open blocking
findings and extensions.score >= <min_score>. If your score is below <min_score>,
you MUST return changes_requested with at least one concrete, in-scope blocking
finding stating what prevents reaching <min_score>; never invent out-of-scope
demands to justify a lower score.
Reuse the canonical C-prefixed ID for any earlier finding you address; give new
findings provisional IDs <seat-key>-01, <seat-key>-02, and so on. For each listed
dispute, state whether you uphold or refute the finding, with evidence.
```

