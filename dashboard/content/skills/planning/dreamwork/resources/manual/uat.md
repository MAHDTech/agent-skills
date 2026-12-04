+++
title = "uat"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Final sweep, landing and PR UAT

## Partial-run check (parked issues)

When every selected issue is either `staged` on `dreamwork/<run-id>` or `parked` /
`blocked_by_parked`:

- **If any issue is parked:** stop before running the final sweep, landing or
  opening a PR. Keeping `captured_branch` untouched avoids partial landing comments
  and prevents spending review-bot tokens on an incomplete PR.
  1. Verify all owned services are stopped.
  2. Set `run.json` status to `paused` and write a concise pause report in local
     state (`uat/pause-<n>.md`) listing:
     - every parked issue with its reason, evidence, options and Architect
       recommendation;
     - any unresolved disputes or Tier C questions;
     - the completed issues currently staged on `dreamwork/<run-id>` and their
       council score tables;
     - two explicit choices for the human: answer/unblock the parked issues
       (continuing on `dreamwork/<run-id>`) or approve landing and opening a PR for
       the completed subset only.
  3. Notify the human (see [autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md)) and end the turn.
  4. Do not land or open a PR until the human either unblocks the parked issues or
     explicitly approves shipping the completed subset. If shipping a subset
     requires history surgery the plan did not anticipate, ask the human rather
     than rewrite history.
- **If all selected issues are staged** (or the human explicitly approved shipping
  the completed subset): proceed straight to [final merged sweep](#final-merged-sweep).

## Final merged sweep

Before fast-forwarding `captured_branch` and opening the Draft PR, verify the exact
combined tree that will land:

1. Check the captured source checkout: verify it is still the captured repository,
   on `captured_branch`, and clean. If not, set status `paused` and ask the human.
   If `captured_branch` has moved past the run's `base_commit`, dispatch the
   Implementer to rebase `dreamwork/<run-id>` onto the current `captured_branch`
   head first, so the sweep tests the exact tree that will land.
2. Dispatch the Reviewer target in a fresh worktree reset to the run-branch head:
   - **Multi-issue run, or any run with a rebase or reconciliation:** dispatch with
     T3 `role: "review"` in final merged sweep mode (see
     [role briefs](@/skills/planning/dreamwork/resources/manual/role-briefs.md#reviewer)). The Reviewer runs preflight, runs all
     `final`-tier gates and any other gate whose `run_by` includes
     `run_verification`, and performs a cross-issue code review sweep of the
     combined diff from the reconciled captured-branch head to `run_head` (which
     equals `base_commit..run_head` when `captured_branch` did not advance, so
     unrelated upstream commits absorbed by a rebase are excluded), checking for
     cross-issue integration bugs, conflicting assumptions, duplication, dead code
     and end-to-end journey gaps.
   - **Single-issue run with no rebase or reconciliation:** that exact commit just
     cleared per-issue Reviewer and Council (`>= council.min_score`). Dispatch with
     T3 `role: "test"` and `"role": "verifier"` in the receipt (see
     [role briefs](@/skills/planning/dreamwork/resources/manual/role-briefs.md#run-verification)) to run all `final`-tier and
     `run_verification` gates only without duplicating code review.
3. If a final or `run_verification` gate fails, or the cross-issue sweep raises
   blocking findings:
   - Reserve `sweep_repair_round` and reset `sweep_council_round` to `0` in
     `run.json` before dispatch (bounded by `workflow.max_repair_rounds`; see
     [records](@/skills/planning/dreamwork/resources/manual/records.md#counters-and-findings)). If `sweep_repair_round` is
     exhausted, stop before landing, set status `paused`, and notify the human
     with full evidence.
   - Identify the responsible issue(s) from the evidence (or use the union of staged
     issue scopes for cross-issue fixes) and dispatch the Implementer in
     `sweep_repair` mode (`issue_id: "run"`), listing every `final`-tier gate and
     every other gate whose `run_by` includes `run_verification`.
   - Dispatch a fresh Reviewer in a worktree reset to that **exact repair
     candidate** (never the stale `dreamwork/<run-id>` head) to run every
     `final`-tier and `run_verification` gate and code-review the repair diff
     (including on single-issue runs: any product edit invalidates prior
     acceptance). If the Reviewer returns `changes_requested`, reserve the next
     `sweep_repair_round` (bounded by `workflow.max_repair_rounds`) before
     dispatching the Implementer retry starting from the latest repair candidate;
     on exhaustion, pause before landing and notify the human.
   - If the sweep fix changes product behaviour or requires a Tier B amendment,
     reserve `sweep_council_round` (bounded by `workflow.max_council_rounds`) and
     dispatch the council in `final` mode (`issue_id: "run"`, per-seat
     `>= council.min_score`; see [council](@/skills/planning/dreamwork/resources/manual/council.md)) on that exact repair
     candidate. On any Reviewer- or Council-driven retry before `dreamwork/<run-id>`
     advances, the Implementer starts from the latest repair candidate (preserving
     prior fixes; any Reviewer rejection of a Council-driven re-repair also
     reserves `sweep_repair_round` so no Reviewer loop is unbounded) while the
     Architect retains the original `run_head` for final compare-and-swap
     validation.
   - Once accepted (Reviewer, plus Council when required), stage the repair
     candidate onto `dreamwork/<run-id>` via compare-and-swap
     (`git update-ref refs/heads/<run-branch> <candidate> <run-head>`) and update
     `run_head` in `run.json` (see [records](@/skills/planning/dreamwork/resources/manual/records.md#staging-on-the-run-branch)).
     Repeat step 3 if another gate or sweep finding remains open, up to the
     `sweep_repair_round` limit.
4. Verify all owned services are stopped.

For audits there is no run branch: run verification checks the accepted report at
`base_commit` and delivers it directly to the human (see [audits](#audits)).

## Landing

Automatically after [final merged sweep](#final-merged-sweep) passes (authorised by
Gate 1 for full runs, or by explicit human approval of a partial subset):

1. Re-verify the captured source checkout is still the captured repository, on
   `captured_branch`, and clean. If not, stop and ask the human.
2. Fast-forward: `git merge --ff-only <run-branch>`. Never land a tree that failed
   the final merged sweep, and never create a merge commit the plan did not
   approve. Landing adds no other commit: run records stay in local state.
3. Update GitHub for each landed issue (covered by Gate 1 standing authority; see
   [autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md)):
   - remove `active_label` if the project configures one;
   - tick every verified automated acceptance-criteria Markdown checkbox (`- [ ]`
     to `- [x]`) in the issue body while leaving planned human-only checkboxes
     unchecked for Gate 2, and verify whether any non-human-only unchecked
     task-list item remains outside fenced code blocks (see
     [acceptance-criteria checkboxes](@/skills/planning/dreamwork/resources/manual/issues.md#acceptance-criteria-checkboxes));
     never silently tick an unverified item;
   - post one landing summary comment (format below);
   - apply `closing_policy`:
     - `pr_merge` (default, PR delivery): leave the issue open so the PR's
       `Closes #N` closes it on merge.
     - `close_on_landing` (direct delivery without a PR, for projects that push
       directly without pull requests): with `yolo: false`, leave the landed
       issues open and pause at `landed` for Gate 2 human acceptance (so the human
       can verify the landed branch and any human-only checks before issues close
       and the run completes). Only after explicit human acceptance (or under
       `--yolo` with zero unresolved checkboxes) close the landed issues and close
       the Milestone when every issue in it is closed and authorised.
4. Record each issue as `landed` with its landed commit and tree, write the final
   council score tables to `run.json`, and set run status `landed`.
5. For any issues excluded under an approved partial delivery, remove
   `active_label` (keeping `parked_label` only on parked issues; see
   [issues that do not land](@/skills/planning/dreamwork/resources/manual/issues.md#issues-that-do-not-land)).
6. Under `closing_policy: close_on_landing` (direct delivery), verify all owned
   services are stopped; with `yolo: false`, notify the human at `landed` for Gate
   2 acceptance before closing issues and setting the final run status
   (`completed` or `partial`; see [final run status](@/skills/planning/dreamwork/resources/manual/records.md#final-run-status)).
   With `yolo: true` and zero unresolved checkboxes, close the landed issues and
   set the final run status now. Under `closing_policy: pr_merge` (default),
   continue immediately with [pull request delivery](@/skills/planning/dreamwork/resources/manual/pull-request.md).

### Landing summary comment

Keep it short. No secrets, machine paths or em-dashes. Post it with
`comment_on_issue` (or `gh issue comment <number> --body-file <file>`):

```markdown
**Dreamwork landed** in run `<run-id>` on `<captured-branch>`

- Commit: `<40-hex landed commit SHA>`
- Changes: <one to three sentences in user terms>
- Verification: <final gate ids and results>; Reviewer, council and final sweep accepted
- Closing: <"closes when the pull request merges" or "closed on landing">
```

## Gate 2: PR UAT

For delivery runs, the Ready, CI-green, review-bot-clean PR is Gate 2 (human UAT,
approval and merge). There is no separate local pre-PR UAT gate.

- **UAT checklist in the PR body:** [pull request delivery](@/skills/planning/dreamwork/resources/manual/pull-request.md) puts
  the user-facing UAT checklist (what changed per issue, steps to try, expected
  results, visual verification summary and any human-only checks) directly in the
  Dreamwork PR summary alongside final gate results, council score tables, repair
  and fallback counts, key Tier A/B decisions and known limitations. Keep it free
  of secrets and machine paths.
- **Approved and merged:** the human reviews, tests and merges the PR on GitHub
  (or `--yolo` merges once CI, bots and branch protection allow). Post-merge
  closure runs per [after merge](@/skills/planning/dreamwork/resources/manual/pull-request.md#after-merge).
- **Human findings / changes requested:** if the human requests changes on the PR
  or reports PR UAT findings in the thread, record each finding (`U01`, ...) and
  address confirmed findings through the Ready-stage PR repair pipeline
  (Implementer in `ci_repair` mode -> fresh Reviewer -> Council
  `>= council.min_score`, demoting back to Draft before pushing whenever Draft CI
  exists; see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md#ready-stage)), then return the
  updated green, bot-clean Ready PR to the human. Never resolve human PR threads
  without explicit human direction.
- **Rejected or abandoned:** keep branches and worktrees and record the decision in
  local state; records never go to Git. Remove `active_label` from affected GitHub
  issues; issues the run parked keep `parked_label`, and no other issue gets it
  (see [issues that do not land](@/skills/planning/dreamwork/resources/manual/issues.md#issues-that-do-not-land)). Never delete
  or close GitHub issues or milestones for this; they stay open for the human to
  decide.

## Audits

An audit has no run branch and no PR. After Researchers, Reviewer and final council
accept the report, run verification checks the accepted report at `base_commit`.
Then deliver the report directly to the human as Gate 2, together with any proposed
follow-up GitHub issues (not yet created). If the human approves follow-up issues,
create them in the [issue body shape](@/skills/planning/dreamwork/resources/manual/issues.md#issue-body-shape) (assigning them
to the run's Milestone when one exists, and ending with the
[GUARDS handoff](@/skills/planning/dreamwork/resources/manual/issues.md#guards-handoff)). The report and all run records stay in
local state; nothing is committed. Once the report is delivered and any approved
follow-up issues exist, set the run status to `completed` (see
[final run status](@/skills/planning/dreamwork/resources/manual/records.md#final-run-status)).

