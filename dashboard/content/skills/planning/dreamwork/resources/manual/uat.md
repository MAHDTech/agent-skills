+++
title = "uat"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# UAT and landing

## Run verification

When every issue is staged or parked:

1. Dispatch the Reviewer target in a fresh worktree with T3 `role: "test"` to
   reset its checkout to the run-branch head, run preflight, and run the plan's
   final gates. The brief must instruct the child to write `"role": "verifier"`
   in its returned receipt (required for Architect receipt validation). It does
   not review code. Its receipt is the run-level gate evidence.
2. If a final gate fails, find the responsible issue from the evidence and send it
   back through repair, Reviewer verification and restaging. If the cause is unclear
   or spans issues, park the run's remaining work as not converged and report it.
3. Keep that worktree. It is the UAT checkout. Record its path and head locally.

For audits there is no run branch: run verification checks the accepted report at
`base_commit`, and that report is the UAT subject.

## The packet

Write `uat/packet-<n>.md` in local state. The human should be able to finish it in
about ten minutes. Lead with what needs them.

1. **Decisions needed:** every Tier C question, parked issue and unresolved dispute.
   Give the evidence, options and the Architect's recommendation for each.
2. **How to run it:** the project's UAT launch command and checkout, how to reach
   the app, and the run-branch head it shows.
3. **Checklist per issue:** what changed in user terms, the steps to try, the
   expected result, and screenshots or recordings captured by agents. Mark the
   steps that only a human can do (physical actions, real devices, taste).
4. **Evidence summary:** final gate results, council score tables, repair and
   recovery counts, fallbacks used, Tier A and B decisions, and reclassified scope
   creep. The Dreamwork PR summary reuses it, so keep it free of secrets and
   machine paths.
5. **Known limitations** and proposed follow-up issues (not yet created).

Set run status `awaiting_uat`, notify the human (autonomy manual) and end the turn
with owned services stopped.

## Running UAT

On `uat`:

1. Recheck that the UAT checkout is at the recorded head and clean. Start the UAT
   environment there with project isolation rules, recording ownership locally.
2. Walk the human through the packet. Record every verdict, answer and finding
   verbatim with its message reference in `uat/decision-<n>.json`. An ambiguous
   answer gets one clarifying question, not an assumption.
3. Tear down the environment and verify it stopped.

Outcomes:

- **Approved:** land the approved issues. Unless `run.json` already has
  `yolo: true`, ask whether to continue with PR delivery after landing, and record
  the answer verbatim.
- **Findings:** each human finding gets an ID (`U01`, ...). Send them through the
  Implementer, then a fresh Reviewer that also checks each finding's fix. UAT
  repairs have their own counter and do not consume `max_repair_rounds`. Rerun the
  council only if the human asks or the fix needs a Tier B decision. Build a new
  packet; only the human closes `U` findings.
- **Partial approval:** land approved issues whose dependencies are also approved,
  following the same landing rules, and keep the rest on the run branch for repair.
  Issues left out of the landing follow the same label rule as rejected ones
  (below).
  If landing a subset needs history surgery the plan did not anticipate, ask the
  human rather than rewrite history.
- **Rejected, abandoned or stopped:** keep branches and worktrees and record the
  decision in local state; records never go to Git. Remove `active_label` from the
  affected GitHub issues; issues the run parked keep `parked_label`, and no other
  issue gets it (see [issues](@/skills/planning/dreamwork/resources/manual/issues.md#issues-that-do-not-land)). Never delete or
  close GitHub issues or milestones for this; they stay open for the human to
  decide.

## Landing

Only after explicit UAT approval, in the captured source checkout:

1. Verify it is the captured repository, on the captured branch, and clean. If not,
   stop and ask. The human is present at this point.
2. If the source branch has moved past the run's `base_commit`, dispatch the
   Implementer to rebase the run branch onto it in the UAT checkout, then a fresh
   Reviewer to verify the rebase and rerun final gates. Tell the human what changed
   between the tree they tested and the tree that will land, and get a yes if the
   rebase touched anything they tested.
3. Fast-forward: `git merge --ff-only <run-branch>`. Never land a tree that no
   Reviewer has verified, and never create a merge commit the plan did not approve.
   Landing adds no other commit: run records stay in local state.
4. Update GitHub for each landed issue. Gate 1 standing authority covers these
   writes once UAT is approved (see [autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md)):
   - remove `active_label` if the project configures one;
   - tick every verified acceptance-criteria Markdown checkbox (`- [ ]` to
     `- [x]`) in the issue body and verify whether any unchecked task-list item
     remains outside fenced code blocks (see
     [acceptance-criteria checkboxes](@/skills/planning/dreamwork/resources/manual/issues.md#acceptance-criteria-checkboxes));
     never silently tick an unverified item, and stop to ask the human before
     closing or merging if any unchecked box remains;
   - post one landing summary comment (format below);
   - with the default `closing_policy: pr_merge`, leave the issue open: the PR's
     `Closes #N` closes it on merge;
   - with `closing_policy: close_on_landing` in `AGENTS.md`, close it now (once
     no unresolved task-list checkboxes block closure), then close its Milestone
     only when every issue in the Milestone is closed or the human asks.
5. Record each issue as `landed` with its landed commit and tree, write the final
   council score tables to `run.json`, and set run status `landed`. Under
   `close_on_landing` with no PR delivery requested, the run then ends `completed`
   or `partial`; under `pr_merge` without PR delivery it rests at `landed` (see
   [final run status](@/skills/planning/dreamwork/resources/manual/records.md#final-run-status)).
6. Verify all owned services are stopped. List the remaining worktrees and the run
   branch, and offer to clean them up. Keep the initiating checkout and its local
   state until the run is terminal (see [retention](@/skills/planning/dreamwork/resources/manual/records.md#retention)). T3
   Code settles this thread when the linked PR merges, so cleanup left for after
   the merge may never run here; the next run's planning sweeps terminal runs'
   leftovers before it starts.
7. If the human asked for PR delivery, or `run.json` has `yolo: true`, continue
   with [pull request delivery](@/skills/planning/dreamwork/resources/manual/pull-request.md). CI and review-bot fixes found
   there dispatch the Implementer in `ci_repair` mode, then a fresh Reviewer.
   Otherwise do not push, publish or open a PR unless the human asks separately.

### Landing summary comment

Keep it short. No secrets, machine paths or em-dashes. Post it with
`comment_on_issue` (or `gh issue comment <number> --body-file <file>`):

```markdown
**Dreamwork landed** in run `<run-id>` on `<captured-branch>`

- Commit: `<40-hex landed commit SHA>`
- Changes: <one to three sentences in user terms>
- Verification: <final gate ids and results>; Reviewer and council accepted; UAT approved
- Closing: <"closes when the pull request merges" or "closed on landing">
```

### Audits

An audit has no run branch. After UAT approval, deliver the accepted report to the
human and, if the human approved them at UAT, create the planned follow-up GitHub
issues in the [issue body shape](@/skills/planning/dreamwork/resources/manual/issues.md#issue-body-shape) (creating them in the
run's Milestone when one exists, and ending with the
[GUARDS handoff](@/skills/planning/dreamwork/resources/manual/issues.md#guards-handoff)). The report and all run
records stay in local state; nothing is committed. Once the report is delivered and
any approved follow-up issues exist, set the run status to `completed` (see
[final run status](@/skills/planning/dreamwork/resources/manual/records.md#final-run-status)).

