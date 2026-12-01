+++
title = "pull-request"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Pull request delivery

PR delivery takes landed work from the captured branch to `pr_base_branch` through
a GitHub pull request. It runs only after Gate 2 UAT approval and landing (see
[UAT and landing](@/skills/planning/dreamwork/resources/manual/uat.md)). PR merge approval is delivery, not a third Dreamwork
gate: the human already accepted the work at UAT, and this stage only proves that
CI and review bots agree before the merge.

## When it starts

PR delivery starts when either holds:

- the human asks for it at or after UAT (for example "open a PR" or "deliver this
  as a pull request"); `yolo` stays `false` and the human merges;
- the run was invoked with `--yolo`, or the human gives an explicit post-UAT
  instruction to merge without waiting for them. Set `run.json` `yolo: true`. It
  survives `resume`, and only a human message or a
  [foreign-commit downgrade](#foreign-commits) turns it off.

Gate 1 never grants `git push`, PR creation or merging. Without one of the
triggers above, PR delivery does not run and nothing is pushed: under
`closing_policy: pr_merge` the run rests at `landed` (see
[final run status](@/skills/planning/dreamwork/resources/manual/records.md#final-run-status)).

## Tools

Use the T3 Code PR tools. Use the `gh` CLI only when a T3 tool is unavailable, and
record which path served each step.

| Step | T3 Code tool | `gh` equivalent |
| --- | --- | --- |
| Find an existing PR | `pull_request_list` | `gh pr list --head <branch> --state all --json number,url,state` |
| Open the PR | `pull_request_create` | `gh pr create --base <pr_base_branch> --head <branch> --title <title> --body-file <file>` |
| Link it to the thread | `link_pull_request` | none |
| Read state, checks, threads | `pull_request_read` with `include: ["checks", "threads", "comments"]` | `gh pr view <n> --json state,headRefOid,mergeable,reviews,statusCheckRollup` and `gh api graphql` on `reviewThreads` |
| Wait for change | `watch_pull_request` | none: end the turn and read the PR on `resume` |
| Diagnose a failed check | `ci_logs` | `gh run view <run-id> --log-failed` |
| Rerun a flaky check | `ci_rerun` | `gh run rerun <run-id> --failed` |
| Reply to and resolve a thread | `pull_request_respond` | `gh api graphql` with `addPullRequestReviewThreadReply`, then `resolveReviewThread` |
| Merge | `pull_request_merge` with `expectedHeadSha` (and `auto: true` for auto-merge) | `gh pr merge <n> --match-head-commit <sha> [--auto] [--merge or --squash or --rebase]` |
| Stop waiting | `unwatch_pull_request` | none |

Never poll, sleep, loop on `gh pr checks --watch`, or schedule wakeups. A watch
wakes the thread; until then, end the turn.

Wherever this manual says watch, call `watch_pull_request` and set
`pr.watch_active: true`. Wherever it says unwatch, call `unwatch_pull_request` and
set `pr.watch_active: false`, so `resume` never rearms a watch the run dropped.

## Live PR state

Record the PR in `run.json` before any other PR action, so `resume` never opens a
second one:

```json
{
  "pr": {
    "number": 123,
    "url": "https://github.com/<owner>/<repo>/pull/123",
    "base_branch": "<pr_base_branch>",
    "head_sha": "<40-hex head commit Dreamwork verified>",
    "status": "open",
    "watch_active": true,
    "ci_repair_round": 0,
    "flake_reruns": 0
  }
}
```

`pr.status` is one of:

| `pr.status` | Meaning | `run.json` status |
| --- | --- | --- |
| `open` | PR created, checks not yet reported on `head_sha` | `pr_open` |
| `ci_pending` | Checks or required review bots still running, or a CI or thread repair is in progress | `ci_pending` |
| `changes_requested` | Waiting on the human: a human reviewer requested changes, a repair or flake budget is exhausted, a fix would change UAT-verified behaviour, or a required review bot never reviewed the head | `paused` |
| `ready` | CI green, required review bots done, every review-bot thread resolved, no human changes requested | `ci_pending` (transient) |
| `awaiting_merge` | Ready, handed to the human or queued for auto-merge | `awaiting_merge` |
| `merged` | Merged on GitHub | `merged`, then `completed` or `partial` |
| `closed` | Closed without merge | `paused` until the human decides |

Append an event for every transition and update `status.md`, as for any other run
state change (see [records](@/skills/planning/dreamwork/resources/manual/records.md)).

## Opening the PR

1. **Branch preconditions.** The PR head is the captured branch. If the captured
   branch equals `pr_base_branch`, there is nothing to open a PR from: stop and ask
   the human whether to push directly (outside this manual) or create a feature
   branch at the landed commit following project branch conventions. Never push to
   `pr_base_branch` unasked.
2. **No duplicates.** Look for an open PR from the head branch. If one exists and
   `run.json` already records it, continue with it; if `run.json` does not, show it
   to the human and ask before reusing or replacing it.
3. **Base advance.** If `pr_base_branch` has moved and GitHub reports conflicts, or
   the repository requires an up-to-date branch, reconcile as a CI repair (below).
   Merge the base into the PR branch, or rebase only when the project contract says
   so. History rewrite needs explicit human approval and `--force-with-lease`.
4. **Push.** Push the captured branch with upstream tracking. Never force-push
   without explicit human approval.
5. **Create.** Open the PR against `pr_base_branch` with a title following the
   project's commit rules and the Dreamwork PR summary as the body. Record `pr`
   immediately, link the PR to the thread, then watch it.

## Dreamwork PR summary

The PR body is the durable human-facing record of the run. Run records stay in
local state. Use repository-relative paths only, no secrets, no machine paths and
no em-dashes.

```markdown
## Summary

<two to four sentences: what the run delivered and why>

Closes #<number>
Closes #<number>

## Issues

| Issue | Change | Landed commit |
| --- | --- | --- |
| #<number> <title> | <one-line change summary> | `<short-sha>` |

## Verification

| Gate | Result | Evidence |
| --- | --- | --- |
| <gate-id> | passed | run verification on `<short-sha>` |

UAT: approved by the human on <date>.

## Council

| Issue | <seat name> | <seat name> | Rounds |
| --- | --- | --- | --- |
| #<number> | <score> | <score> | <n> |

## Run

- Run: `<run-id>`
- Repairs: <n>; UAT repairs: <n>; infrastructure recoveries: <n>; fallbacks: <list or none>
- Key decisions: <Tier A and B decisions in one line each, or none>
- Parked or follow-up: <parked issues and proposed follow-ups, or none>
```

Write a `Closes #N` line only for issues that landed. Under partial approval, list
unlanded issues under "Parked or follow-up" without a closing keyword. `Closes #N`
closes issues only when the PR merges into the repository's default branch; if
`pr_base_branch` is not the default branch, say so in the summary.

## CI gating

Never merge, enable auto-merge or report ready while any check on `pr.head_sha` is
pending or failing.

1. Wait with `watch_pull_request`. On wake, read the PR and its checks for the
   current head. If the head differs from `pr.head_sha`, see "Foreign commits"
   below.
2. Ready on CI means every check reported on `pr.head_sha` has completed and
   passed (skipped or neutral only when the check's own workflow conditions skipped
   it). A failing check the repository does not require still blocks, unless the
   human explicitly waives it; record the waiver as a decision.
3. For each failure, read `ci_logs` and classify it with the infrastructure rule in
   [records](@/skills/planning/dreamwork/resources/manual/records.md#infrastructure-recovery):
   - **Infrastructure flake** (runner loss, outage, rate limit, network fetch):
     increment `pr.flake_reruns`, then `ci_rerun` the failed jobs. Reruns are
     bounded by `workflow.max_infrastructure_recovery_attempts`.
   - **Real defect** (compile error, failing test, lint, any failure you cannot
     prove is infrastructure): run a CI repair.
4. **CI repair.** Increment `pr.ci_repair_round` before dispatch; it is bounded by
   `workflow.max_repair_rounds`. Dispatch the Implementer in `ci_repair` mode in a
   fresh worktree reset to `pr.head_sha`, with the failing check, its log excerpt
   and the gate commands. Then dispatch a fresh Reviewer on the exact candidate. When
   the Reviewer accepts, fast-forward the captured branch in the source checkout
   (`git merge --ff-only <candidate>`), disarm auto-merge (below), push, set
   `pr.head_sha`, and wait again.
5. If a fix changes behaviour the human verified at UAT, do not push it: unwatch,
   set `pr.status: changes_requested`, and ask the human to confirm the change.
6. When a budget is exhausted, unwatch, set `pr.status: changes_requested`, record
   the evidence and notify the human. Never merge to escape a red build.

**Disarm auto-merge before every Dreamwork push.** Before pushing any CI repair,
review-bot fix or base reconciliation to the PR branch, check whether GitHub
auto-merge is enabled and, if so, disable it (`gh pr merge <n> --disable-auto`).
Otherwise GitHub could merge the new head as soon as its checks pass, before
review bots and threads are settled. Re-enable it only through the
[merge policy](#merge-policy) once the new head is ready.

## Review threads

Every push resets readiness: new heads bring new checks, new bot reviews and new
threads.

1. **Required review bots.** For each login in `required_review_bots`, wait until
   it has submitted a review on `pr.head_sha`. Until all have, the PR is not ready,
   even with green CI. This keeps `--yolo` from racing ahead of Copilot. Stop
   waiting for a bot when every check on `pr.head_sha` has completed, no check run
   or pending review request for that bot is still active, and the next watch wake
   still shows no review from it on `pr.head_sha`. Then unwatch, set
   `pr.status: changes_requested`, and notify the human that the review is missing
   (they can request it again or waive it). Never declare ready without it.
2. **Read every unresolved thread** with `pull_request_read` and
   `include: ["threads"]`, including outdated ones.
3. **Review-bot threads** (Copilot and other bot accounts). Verify each claim
   against the source at `pr.head_sha`, then either:
   - **Fix:** run it as a CI repair (same counter, Implementer then Reviewer), push,
     then reply with the fixing commit SHA and what changed, and resolve the thread;
     or
   - **Decline:** reply with evidence (file and line, the code that already handles
     the case, or why it is out of the approved scope, proposing a follow-up issue
     where useful), then resolve the thread.

   Never resolve a thread without a reply.
4. **Human reviewer threads.** Never reply to, resolve or dismiss them without
   explicit human direction. Summarise them for the human. A human review that
   requests changes sets `pr.status: changes_requested`, and its fixes go through
   the CI repair path only after the human says what they want.

## Merge policy

The hard rule for both modes: **never use `--admin`**, never bypass or disable
branch protection, never dismiss reviews, never turn off required checks, and never
merge a head other than `pr.head_sha`.

The PR is ready when CI is green on `pr.head_sha`, every `required_review_bots`
login has reviewed that head, every review-bot thread is resolved, and no human
review requests changes. Then:

- **Default (`yolo: false`).** Set `pr.status: awaiting_merge` and run status
  `awaiting_merge`, unwatch, and notify the human with the PR link, the check
  summary, any human threads, and Milestone status (open and closed issue counts).
  The human reviews, approves and merges.
- **`--yolo` (`yolo: true`).** Merge with `pull_request_merge`, passing
  `expectedHeadSha: pr.head_sha` and the project's `pr_merge_method` (or the
  repository default). If GitHub cannot merge yet but its rules will allow it once
  satisfied, enable auto-merge (`auto: true`, or `gh pr merge --auto`) and keep the
  watch until it merges.
- **Protection needs a human.** If branch protection requires a human approval that
  normal merge or auto-merge cannot satisfy, refuse `--admin`, set
  `pr.status: awaiting_merge`, unwatch, and tell the human plainly what approval is
  missing.

`--yolo` merges only commits Dreamwork verified. If the PR head contains commits
Dreamwork did not push, downgrade to the default mode as
[foreign commits](#foreign-commits) describes.

### After merge

1. Set `pr.status: merged` and run status `merged`.
2. Confirm each landed issue closed. If one stayed open (for example, the base is
   not the default branch), close it with `set_issue_state`, citing the merged PR.
3. Milestone: read its open issue count
   (`gh api repos/{owner}/{repo}/milestones/<number>`). With `yolo: true`, close it
   only when every issue in it is closed
   (`gh api -X PATCH repos/{owner}/{repo}/milestones/<number> -f state=closed`).
   With `yolo: false`, report the count and offer to close it when all are closed;
   close it only on the human's yes.
4. Unwatch, set the final run status (`completed`, or `partial` when only a subset
   of the selected issues landed; see
   [final run status](@/skills/planning/dreamwork/resources/manual/records.md#final-run-status)), and report.

## Foreign commits

If the PR head moves to commits Dreamwork did not push (a human or another tool
pushed):

1. If auto-merge is enabled, disable it first (`gh pr merge <n> --disable-auto`),
   so GitHub cannot merge the unverified head once its checks pass.
2. Set `run.json` `yolo: false` and append an event giving the foreign head as the
   reason, so `resume` keeps the downgrade. Only a new explicit human instruction
   sets it back to `true`.
3. Record the new head and wait for CI on it.
4. Tell the human what changed. Never force-push over their commits.

## Status and resume

When the run status is `pr_open`, `ci_pending`, `awaiting_merge`, `merged` or
`paused` with a `pr` recorded, `status` and `resume` read the PR before anything
else.

`status` only reports: it describes what GitHub shows (for example "merged on
GitHub; `resume` will finish closure") and never changes `run.json`, issues,
milestones or watches, and never pushes, replies, resolves or merges. `resume`
reconciles:

- **Merged** while the thread was not watching, whoever merged it (a human under
  `yolo: false`, or GitHub auto-merge under `yolo: true`) and whatever the
  `closing_policy`: set `pr.status: merged` and run status `merged`, then run
  [after merge](#after-merge) steps 2 to 4. Step 3 keeps its `yolo` rule: close
  an all-closed Milestone under `yolo: true`, otherwise report and offer to close
  it.
- **Closed without merge:** set `pr.status: closed`, unwatch, keep the run
  `paused`, and ask the human whether to reopen, replace or abandon delivery. Never
  reopen it unasked.
- **Still open:** reconcile `pr.head_sha`, checks and threads with GitHub, rearm
  `watch_pull_request` if `pr.watch_active` was true and the PR is not waiting on
  the human, and continue from the matching section above.

