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
a GitHub pull request. It runs automatically after Stage 5 final sweep and Stage 6
landing (see [sweep and landing](@/skills/planning/dreamwork/resources/manual/uat.md)), under Gate 1 standing authority. The
resulting Ready, CI-green, review-bot-clean pull request is **Gate 2** (human UAT,
approval and merge).

By default the PR opens as a Draft. Draft CI must pass before the PR is marked
ready for review, so review bots such as Copilot never burn tokens scanning a
broken build. After promotion, Dreamwork waits for ready-stage CI and review bots
together, fixes everything verified in one batched repair pass (**Implementer ->
Reviewer -> Council `>= council.min_score`**), and whenever Draft CI exists demotes
the PR back to Draft before pushing so Draft CI proves the fix green before Copilot
scans again.

## When it starts

PR delivery starts automatically after Stage 6 landing for every delivery run using
`closing_policy: pr_merge` (the default):

- **Default (`yolo: false`):** Gate 1 standing authority covers pushing
  `pr.head_branch`, opening the Draft PR, running Draft CI repairs, promoting to
  Ready, running Ready-stage CI and review-bot repairs (including Draft demotion
  when Draft CI exists), and replying to and resolving review-bot threads. Once the
  Ready PR is green and bot-clean, Dreamwork stops at `awaiting_merge` (Gate 2) so
  the human performs PR UAT, approves and merges.
- **`--yolo` (`yolo: true`):** set from the `--yolo` invocation flag or an explicit
  human instruction to merge without waiting for Gate 2. It survives `resume`, and
  only a human message or a [foreign-commit downgrade](#foreign-commits) turns it
  off. It authorises a normal merge or GitHub auto-merge once all readiness checks
  pass, never `--admin`.

Under `closing_policy: close_on_landing` with no PR workflow, PR delivery does not
run unless the human explicitly asks for a pull request.

## Tools

Use the T3 Code PR tools. Use the `gh` CLI only when a T3 tool is unavailable or
its response lacks evidence a step needs, and record which path served each step.
For example, `pull_request_read` reports review state but not the reviewed commit,
so read `gh api --paginate repos/{owner}/{repo}/pulls/<n>/reviews` and compare each
review's `commit_id` with `pr.head_sha`.

| Step | T3 Code tool | `gh` equivalent |
| --- | --- | --- |
| Find an existing PR | `pull_request_list` | `gh pr list --head <branch> --state all --json number,url,state` |
| Open the PR | `pull_request_create` with `draft: true` (omit it when `pr_draft_first: false`) | `gh pr create --draft --base <pr_base_branch> --head <branch> --title <title> --body-file <file>` (no `--draft` when `pr_draft_first: false`) |
| Mark ready for review | `pull_request_update` with `ready: true` | `gh pr ready <n>` |
| Convert back to Draft | `pull_request_update` with `ready: false` | `gh pr ready <n> --undo` |
| Link it to the thread | `link_pull_request` | none |
| Read state, checks, threads | `pull_request_read` with `include: ["checks", "threads", "comments"]` | `gh pr view <n> --json state,isDraft,headRefOid,mergeable,reviews,statusCheckRollup` and `gh api graphql` on `reviewThreads` |
| Wait for change | `watch_pull_request` | none: end the turn and read the PR on `resume` |
| Diagnose a failed check | `ci_logs` | `gh run view <workflow-run-id> --log-failed` |
| Rerun a flaky check | `ci_rerun` | `gh run rerun <workflow-run-id> --failed` |
| Reply to and resolve a thread | `pull_request_respond` | `gh api graphql` with `addPullRequestReviewThreadReply`, then `resolveReviewThread` |
| Merge | `pull_request_merge` with `expectedHeadSha` (and `auto: true` for auto-merge) | `gh pr merge <n> --match-head-commit <sha> [--auto] [--merge or --squash or --rebase]` |
| Stop waiting | `unwatch_pull_request` | none |

Never poll, sleep, loop on `gh pr checks --watch`, or schedule wakeups. A watch
wakes the thread; until then, end the turn.

Wherever this manual says watch, call `watch_pull_request` and set
`pr.watch_active: true`. Wherever it says unwatch, call `unwatch_pull_request` and
set `pr.watch_active: false`, so `resume` never rearms a watch the run dropped.

## Live PR state

Record `pr` in `run.json` before any other delivery action, so `resume` never
opens a second PR. Until the PR exists, `number` and `url` are `null`:

```json
{
  "pr": {
    "number": 123,
    "url": "https://github.com/<owner>/<repo>/pull/123",
    "base_branch": "<pr_base_branch>",
    "base_remote": "<remote that hosts pr_base_branch>",
    "base_sha": "<40-hex base commit last fetched and pinned>",
    "push_remote": "<remote that receives head_branch>",
    "head_branch": "<branch the PR is opened from>",
    "head_sha": "<40-hex head commit Dreamwork verified>",
    "status": "open",
    "draft": true,
    "draft_ci_observed": false,
    "watch_active": true,
    "ci_repair_round": 0,
    "ci_council_round": 0,
    "flake_reruns": 0
  }
}
```

`pr.status` is one of:

| `pr.status` | Meaning | `run.json` status |
| --- | --- | --- |
| `open` | PR created, checks not yet reported on `head_sha` | `pr_open` |
| `ci_pending` | Checks or required review bots still running, or a CI or thread repair is in progress | `ci_pending` |
| `changes_requested` | Waiting on the human: a human reviewer requested changes (before confirmation of repairs), a repair, council or flake budget is exhausted, a required job stayed skipped after promotion, a carried-forward check cannot run on the new head, a linked issue still has non-human-only unchecked task-list checkboxes (or human-only checkboxes blocking `--yolo` merge), or a required review bot never reviewed the head or stalled | `paused` |
| `ready` | Marked ready for review (`pr.draft: false`), CI green, required review bots done, every review-bot thread resolved, every automated acceptance-criteria checkbox resolved (explicitly planned human-only checks may remain for Gate 2 UAT) | `ci_pending` (transient) |
| `awaiting_merge` | Ready, handed to the human for Gate 2 PR UAT, re-review and merge (or queued for auto-merge under `--yolo` when no human changes requested or unchecked boxes remain) | `awaiting_merge` |
| `merged` | Merged on GitHub | `merged`, then `completed` or `partial` |
| `closed` | Closed without merge | `paused` until the human decides |

`pr.draft` is `true` while the PR is a Draft on GitHub and `false` once it is ready
for review. `pr.draft_ci_observed` records whether the repository runs Draft-triggered
CI checks on this PR, so Ready-stage repairs know whether to demote back to Draft
before pushing. Both tell `status` and `resume` which stage the PR is in: the
[draft stage](#draft-stage) or the [ready stage](#ready-stage).

Append an event for every transition, including each change of `pr.draft`, and
update `status.md`, as for any other run state change (see [records](@/skills/planning/dreamwork/resources/manual/records.md)).

## Opening the PR

1. **Branch preconditions.** The PR head is the captured branch (or the feature
   branch agreed during planning if the captured branch equalled `pr_base_branch`).
   If `pr.head_branch` still equals `pr_base_branch`, stop and ask the human before
   creating a feature branch or pushing. Never push to `pr_base_branch` unasked.
   When `pr.head_branch` differs from `captured_branch` (an agreed feature branch),
   create that local ref at the landed commit (`git branch <pr.head_branch> <landed-sha>`)
   if it does not yet exist; if the ref already exists at a commit other than
   `<landed-sha>`, stop and ask the human rather than overwriting it or pushing a
   mismatched ref. Record `pr.head_branch` and the landed head as `pr.head_sha`
   before pushing, with `pr.number: null` until the PR exists. `captured_branch`
   stays the landing destination; every push, repair and `resume` uses
   `pr.head_branch`.
2. **Remotes and base.** Never assume a remote named `origin`. Resolve the base
   remote (the GitHub remote of the repository whose `pr_base_branch` the PR
   targets) and the push remote that receives `pr.head_branch` (the same remote
   unless the project contract names a fork), and record them as
   `pr.base_remote` and `pr.push_remote`. Before every reconciliation decision and
   every push, fetch the base (`git fetch <pr.base_remote> <pr_base_branch>`) and
   pin `<pr.base_remote>/<pr_base_branch>` as `pr.base_sha`. Every comparison,
   rebase, merge and commit list in this manual uses that pinned SHA, never a
   tracking ref that may be stale.
3. **No duplicates.** Look for an open PR from `pr.head_branch`. If one exists and
   `run.json` already records it, continue with it; if `run.json` does not, show it
   to the human and ask before reusing or replacing it.
4. **Base advance before creation.** If merging `pr.head_sha` into `pr.base_sha`
   would conflict, or the repository requires an up-to-date branch, reconcile
   before creation. This runs the [CI repair](#ci-gating) path (Draft-stage rigor:
   Implementer + fresh Reviewer, plus council if conflict resolution changes
   product behaviour), sharing its `pr.ci_repair_round` budget, with a PR-level
   brief: issue `pr`, every landed issue as affected, the PR-level repair scope
   (the union of the landed issues' approved scopes with their ratified Tier A and
   approved Tier B additions), and branch `pr.head_branch` pinned at `pr.head_sha`
   with `pr.number: null`. If `pr.head_branch` was never pushed, the Implementer
   works in reconcile mode and rebases `pr.head_sha` onto `pr.base_sha`; if it was
   already pushed, it works in `base_merge` mode and merges `pr.base_sha` without a
   force-push. A fresh Reviewer verifies the result, then the source-checkout check
   applies before `pr.head_branch` and `pr.head_sha` move to it. Skip every PR-only
   operation (disarming auto-merge, reading checks, threads or comments, replying)
   until the PR exists. History rewrite of a pushed branch needs explicit human
   approval and `--force-with-lease`.
5. **Push.** Fetch and pin `pr.base_sha` again, then confirm `pr.head_branch`
   still points at `pr.head_sha`. List every commit the push would publish
   (`git log --oneline <pr.base_sha>..<pr.head_sha>`) and mark each one the run
   reviewed: the commits landing added (from the captured-branch head it
   fast-forwarded from up to the landed head) and accepted repair or
   reconciliation candidates. Every other commit is outside the run's reviewed
   work, whether it predates `base_commit`, reached the captured branch during the
   run (for example a source advance absorbed before the sweep) or was added after
   landing. If there are any, show them to the human and get an explicit yes
   before pushing them or keeping `yolo: true`; until then, push nothing. Then
   push the pinned SHA yourself, before calling `pull_request_create`
   (`git push <pr.push_remote> <pr.head_sha>:refs/heads/<pr.head_branch>`, then set
   upstream tracking to `<pr.push_remote>/<pr.head_branch>`), so a commit added to
   the local branch after verification is never published. Host PR tools run
   `git push` outside the project's shells, so a `pre-push` hook that depends on
   the project contract's command environment (for example a Nix or `devenv`
   shell, a virtualenv or a container wrapper) can fail there. When the
   repository has such hooks, push through that environment (for example
   `<command-env> git push ...`). Every later Dreamwork push repeats this step:
   fetch, pin, inventory, then push the pinned SHA through the same environment.
   Never skip hooks with `--no-verify`, and never force-push without explicit
   human approval.
6. **Create.** Open the PR from `pr.head_branch` against `pr_base_branch` in the
   base remote's repository, with a title following the project's commit rules and
   the Dreamwork PR summary as the body. Unless the project contract sets
   `pr_draft_first: false`, open it as a Draft. If GitHub rejects the draft because
   the repository's plan does not support draft pull requests, open it ready for
   review instead and record that fallback as a decision. Record `pr.number`,
   `pr.url` and `draft` (matching what GitHub created) immediately, and link the PR
   to the thread. A Draft continues in the [draft stage](#draft-stage); a ready PR
   goes straight to the [ready stage](#ready-stage).

## Dreamwork PR summary

The PR body is the durable human-facing record of the run and the UAT checklist for
Gate 2. Run records stay in local state. Use repository-relative paths only, no
secrets, no machine paths and no em-dashes.

```markdown
## Summary

<two to four sentences: what the run delivered and why>

Closes #<number>
Closes #<number>

## Issues

| Issue | Change | Landed commit |
| --- | --- | --- |
| #<number> <title> | <one-line change summary> | `<short-sha>` |

## UAT checklist

- [ ] **#<number> <title>:** <what to verify in user terms, steps to try and expected result>
- [ ] **Human-only checks:** <physical actions, real devices, taste checks, or "none">
- Visual checks verified by agents: <states checked or "none">

## Verification

| Gate | Result | Evidence |
| --- | --- | --- |
| <gate-id> | passed | final merged sweep on `<short-sha>` |

## Council

| Scope | <seat name> | <seat name> | Rounds |
| --- | --- | --- | --- |
| #<number> | <score> | <score> | <n> |
| PR repair (if any) | <score> | <score> | <n> |

## Run

- Run: `<run-id>`
- Repairs: <n>; PR repairs: <n>; infrastructure recoveries: <n>; fallbacks: <list or none>
- Key decisions: <Tier A and B decisions in one line each, or none>
- Parked, known limitations or follow-up: <parked issues, limitations and proposed follow-ups, or none>
```

Write a `Closes #N` line only for issues that landed. Under an approved partial
delivery, list unlanded issues under "Parked, known limitations or follow-up"
without a closing keyword. `Closes #N` closes issues only when the PR merges into
the repository's default branch; if `pr_base_branch` is not the default branch, say
so in the summary. Update the Council and Run sections of the PR body if Ready-stage
PR repairs add council rounds before handing off to Gate 2.

## CI gating

Never merge, enable auto-merge or report ready while any check on `pr.head_sha` is
pending or failing. These rules apply in both the [draft stage](#draft-stage) and
the [ready stage](#ready-stage); the stages decide when a repair is dispatched,
whether Council reviews it, and whether the PR demotes to Draft before pushing.

1. Wait with `watch_pull_request`. On wake, read the PR and its checks for the
   current head. If the head differs from `pr.head_sha`, see "Foreign commits"
   below.
2. Green on CI means every check reported on `pr.head_sha` has completed and
   passed (skipped or neutral only when the check's own workflow conditions skipped
   it). A failing check the repository does not require still blocks, unless the
   human explicitly waives it; record the waiver as a decision.
3. For each failure, read `ci_logs` and classify it with the infrastructure rule in
   [records](@/skills/planning/dreamwork/resources/manual/records.md#infrastructure-recovery):
   - **Infrastructure flake** (runner loss, outage, rate limit, network fetch):
     increment `pr.flake_reruns`, then `ci_rerun` the failed jobs. Reruns are
     bounded by `workflow.max_infrastructure_recovery_attempts` and never push. A
     rerun still in progress counts as a pending check.
   - **Real defect** (compile error, failing test, lint, any failure you cannot
     prove is infrastructure): add it to the next CI repair.
4. **CI repair.** One repair pass fixes everything verified on the current head:
   every real CI failure and, in the ready stage, every review-bot finding verified
   for a fix (see [review threads](#review-threads)) or confirmed human PR UAT
   finding. Increment `pr.ci_repair_round` once per pass and reset
   `pr.ci_council_round` to `0` before dispatch; `pr.ci_repair_round` is bounded by
   `workflow.max_repair_rounds`.
   - Dispatch the Implementer in `ci_repair` mode in a fresh worktree reset to
     `pr.head_sha`, with every failing check and its log excerpt, every verified
     review-bot or human finding with its thread, and all local `final` gate
     commands. A repair can span several landed issues, so the brief names issue
     `pr`, the affected issue IDs, and the PR-level repair scope: the union of the
     landed issues' approved scopes with their ratified Tier A and approved Tier B
     additions (see [role briefs](@/skills/planning/dreamwork/resources/manual/role-briefs.md)). The Implementer fixes them
     together and runs all local `final` gates on one candidate.
   - Dispatch a fresh Reviewer on that exact candidate. If the Reviewer returns
     `changes_requested`, reserve the next `pr.ci_repair_round` (bounded by
     `workflow.max_repair_rounds`) before dispatching the Implementer retry
     starting from the latest repair candidate; on exhaustion, stop, unwatch, set
     `pr.status: changes_requested`, and notify the human.
   - **Council gate by stage:**
     - **Draft-stage CI repair (`pr.draft: true`):** Reviewer acceptance is
       sufficient unless the fix changes product behaviour or requires a Tier B
       amendment, in which case reserve `pr.ci_council_round` (bounded by
       `workflow.max_council_rounds`) and run council in `pr_repair` mode
       (`>= council.min_score`) as below.
     - **Ready-stage PR repair (`pr.draft: false`, covering Copilot/review-bot
       findings, ready-stage CI failures, or human PR change requests):** once the
       Reviewer accepts, reserve `pr.ci_council_round` (bounded by
       `workflow.max_council_rounds`) and dispatch the council in `pr_repair` mode
       on that exact candidate (see [council](@/skills/planning/dreamwork/resources/manual/council.md)). Passing requires every
       responding seat (at least `council.min_seats`) to return `accepted`, zero
       open blocking findings, and a score of at least `council.min_score`
       (default `9/10`). A Council-driven re-repair starts from the latest repair
       candidate and goes to a fresh Reviewer (diffing against `pr.head_sha`)
       before the next `pr.ci_council_round`; if that Reviewer rejects the
       re-repair, the Reviewer retry reserves `pr.ci_repair_round` (bounded by
       `workflow.max_repair_rounds`) so no Reviewer loop is ever unbounded.
       Retain the original `pr.head_sha` for final branch-ref and push validation
       once accepted.
   - Before moving any local branch or pushing, verify the source checkout is still
     the captured repository and clean, and that `pr.head_branch` still points at
     `pr.head_sha`. If not, stop and ask.
   - Move `pr.head_branch` to the accepted candidate (`git merge --ff-only <candidate>`
     when the source checkout has it checked out, otherwise
     `git update-ref refs/heads/<pr.head_branch> <candidate> <pr.head_sha>`), set
     `pr.head_sha` to the candidate, disarm auto-merge (below), apply the Draft
     demotion rule if in the [ready stage](#ready-stage), push once with the fetch,
     pin and inventory of [opening the PR](#opening-the-pr) step 5, reply to and
     resolve fixed review-bot threads (never human threads without direction), and
     wait again.
5. **Base advance on an open PR.** If `pr_base_branch` moves and GitHub reports
   conflicts, or requires an up-to-date branch, fetch and pin `pr.base_sha` (see
   [opening the PR](#opening-the-pr) step 2) and run the same repair path in
   `base_merge` mode: the Implementer merges that pinned `pr.base_sha` into the PR
   head in its own worktree, without force-pushing, and a fresh Reviewer verifies
   the merge (plus council if in the ready stage and conflict resolution touched
   product behaviour). Rebase a pushed branch only when the project contract says
   so.
6. When a repair, council or flake budget is exhausted, unwatch, set
   `pr.status: changes_requested`, record the evidence and notify the human. Never
   merge to escape a red build.

**Disarm auto-merge before every Dreamwork push.** Once the PR exists, before
pushing any CI repair, review-bot fix or base reconciliation to the PR branch,
check whether GitHub auto-merge is enabled and, if so, disable it
(`gh pr merge <n> --disable-auto`).
Otherwise GitHub could merge the new head as soon as its checks pass, before
review bots and threads are settled. Re-enable it only through the
[merge policy](#merge-policy) once the new head is ready.

### Draft stage

While `pr.draft` is `true`, CI runs without review bots, so a broken build is
fixed before Copilot or any other review bot reviews it.

1. **Find the expected draft checks.** An empty check or run list right after
   creation or a push is not proof that none will run: GitHub may still be
   scheduling them. Determine the expected checks from the workflow triggers
   (`.github/workflows/`, `gh workflow list`), the required checks and the project
   contract, then read the checks on `pr.head_sha` and its workflow runs
   (`gh run list --commit <pr.head_sha> --json name,status,conclusion`). Only when
   no workflow would run for a Draft on this head, record `pr.draft_ci_observed: false`
   and [promote](#promotion) now. Never watch a Draft head with nothing expected to
   report, because that watch may never wake.
2. **Wait and repair in Draft.** Otherwise record `pr.draft_ci_observed: true` and
   watch until the expected runs report. Once every check on `pr.head_sha` has
   completed, apply [CI gating](#ci-gating): rerun flakes and send all real
   failures through one Draft-stage CI repair pass (Implementer + fresh Reviewer),
   pushed while staying in Draft. Verified review-bot findings already on the head
   may join that pass.
3. **Promote when green.** When every expected check on `pr.head_sha` has
   completed and passed, promote.

### Promotion

1. Mark the PR ready for review (`pull_request_update` with `ready: true`, or
   `gh pr ready <n>`). Promotion pushes nothing.
2. Set `pr.draft: false` and append the event. Marking the PR ready starts
   workflows that trigger on `ready_for_review`, and the review bots, such as
   Copilot, on the current head. Determine the runs this promotion should start,
   as in the [draft stage](#draft-stage): workflows whose triggers include
   `ready_for_review`, required checks and check suites not yet reported on
   `pr.head_sha`, and every required review bot. Draft checks that already passed
   stay green on the same SHA, so a green check list does not prove the ready-only
   runs have finished: the [ready stage](#ready-stage) waits until every expected
   run has appeared and completed. Watch only while something is expected to
   report; if nothing is, continue in the ready stage without a watch, because
   that watch may never wake.
3. Promotion does not rerun workflows whose `pull_request` trigger omits
   `ready_for_review` (the default types are `opened`, `synchronize` and
   `reopened`), so a job they skipped as a Draft stays skipped on the same SHA.
   Never count such a skipped required or expected job as a ready-stage pass.
   Check the triggers; a rerun reuses the Draft event and skips again, so unless a
   rerun would evaluate the ready state, unwatch, set
   `pr.status: changes_requested` and notify the human.

### Ready stage

While `pr.draft` is `false`:

1. **Wait for both.** Keep watching until every run expected on `pr.head_sha`
   has appeared and completed, and every `required_review_bots` login has reviewed
   that head (or the missing-review or stalled-review rule in
   [review threads](#review-threads) stops the wait). Determine the expected runs
   for the event that produced the head (`ready_for_review` after a promotion,
   `synchronize` after a push) from the workflow triggers, required checks and
   check suites, plus any check carried forward from the previous head (step 2).
   A list of checks that are already green does not prove the expected runs have
   finished, and an empty list counts as complete only when nothing is expected.
   Do not dispatch a repair while either is still running: a push resets the head
   and makes the review bots review again.
2. **Triage everything.** Classify every CI failure with
   [CI gating](#ci-gating) and verify every review-bot thread with
   [review threads](#review-threads). Reply to and resolve declined threads now;
   declines push nothing. A push does not rerun every check (a workflow that
   triggers only on `ready_for_review` does not run on `synchronize`). If a
   verified fix will push a new head anyway, skip `ci_rerun` for an
   infrastructure flake on this head only when the same check is guaranteed to
   run on the new head (its workflow triggers on `synchronize`, or step 3 demotes
   the PR to Draft and the next promotion triggers it). Record each skipped check
   in the event log and carry it forward: the new head is not ready until that
   check has passed there. If no trigger would run it on the new head, unwatch,
   set `pr.status: changes_requested` and notify the human before pushing. If
   nothing needs a fix, rerun the flakes and return to step 1 until the reruns
   settle.
3. **Repair once (Implementer -> Reviewer -> Council `>= min_score`).** If anything
   verified needs a fix (Copilot/review-bot findings, ready-stage CI failures, or
   confirmed human PR UAT findings), run one Ready-stage [CI repair](#ci-gating)
   pass for all of it, with full Council sign-off (`>= council.min_score`) and one
   push:
   - **Demote to Draft when Draft CI exists:** whenever `pr_draft_first` is not
     `false`, the repository supports Draft PRs, and Draft-triggered CI checks
     exist (`pr.draft_ci_observed: true` or workflow triggers confirm Draft checks
     will run), convert the PR back to Draft first (`pull_request_update` with
     `ready: false`, or `gh pr ready <n> --undo`), set `pr.draft: true`, then push
     once. The [draft stage](#draft-stage) verifies Draft CI is green and promotes
     the PR back to Ready so Copilot never spends tokens scanning a commit that
     breaks CI.
   - **Otherwise** (the repository runs no Draft CI, `pr_draft_first: false`, or
     the repository rejects Draft PRs): stay ready for review and push once there.
4. **Ready for Gate 2.** When CI is green on `pr.head_sha`, the required review
   bots are done and every review-bot thread is resolved, update the PR summary's
   Council/Run sections if PR repairs ran, and apply the
   [merge policy](#merge-policy).

## Review threads

Every push resets readiness: new heads bring new checks, new bot reviews and new
threads.

1. **Required review bots.** If `required_review_bots` is empty and `AGENTS.md`
   does not opt out with `none`, treat as required every bot with a pending review
   request or a submitted review on the PR, or whose automatic review the
   repository configuration confirms (for example a Copilot automatic-review
   ruleset), and record them as a decision. A check-only integration that posts
   check runs or commit statuses but never submits a pull request review is not a
   review bot: gate it under [CI gating](#ci-gating) and never add it to
   `required_review_bots`, because the review it would wait for never arrives.
   For each required login, wait until it has submitted a review on
   `pr.head_sha`. Until all have, the PR is not ready, even with green CI. This
   keeps Gate 2 handoff and `--yolo` from racing ahead of Copilot.
   - **Trigger.** Establish whether each bot reviews new pushes or re-promotions by
     itself (Copilot triggers on `ready_for_review`, and on new pushes only when
     review on new pushes is enabled). If it does not trigger automatically,
     request or re-request its review on `pr.head_sha` once the PR is Ready
     (`gh api -X POST repos/{owner}/{repo}/pulls/<n>/requested_reviewers -f 'reviewers[]=<bot-login>'`).
   - **Missing review.** Once every check on `pr.head_sha` has completed and no
     check run or pending review request for that bot is active, read the PR
     afresh (`pull_request_read` plus the reviews read in [tools](#tools)). If the
     bot still has no review on `pr.head_sha`, do not wait for another wake:
     unwatch, set `pr.status: changes_requested`, and notify the human that the
     review is missing (they can request it again or waive it).
   - **Stalled review.** A required bot's check is stalled when every other check
     on `pr.head_sha` has completed, whether it passed or failed, and the bot's
     check has stayed `in_progress` for longer than `review_bot_stale_minutes`
     (15 by default), measured from its latest timestamp (the check run's
     `started_at`, or its workflow run's `updatedAt` when that is later). Do not
     wait for CI to be green first: a failed check and a hung bot would otherwise
     hold [ready stage](#ready-stage) step 1 forever. Check this on each wake and
     on `resume` (`status` only reports it). Inspect the bot's run: a GitHub
     Actions workflow run with
     `gh run view <workflow-run-id> --json status,conclusion,updatedAt,jobs`, or a
     GitHub App check run with `pull_request_read` checks or
     `gh api repos/{owner}/{repo}/commits/<sha>/check-runs`. Then unwatch, set
     `pr.status: changes_requested`, and notify the human with the run state and
     three choices: rerun it, keep waiting (rearm the watch), or proceed without
     that review (a waiver, recorded as a decision). If a wake leaves only the bot
     running and still inside the threshold, tell the human when it will count as
     stalled, because a watch on a hung check may never wake the thread. Never
     wait on a stalled bot indefinitely.

   Never declare ready without every required review.
2. **Read every unresolved thread** with `pull_request_read` and
   `include: ["threads"]`, including outdated ones.
3. **Review-bot threads** (Copilot and other bot accounts). Verify each claim
   against the source at `pr.head_sha`, then either:
   - **Fix:** add it to the stage's single Ready-stage [CI repair](#ci-gating) pass
     (same counter, Implementer -> fresh Reviewer -> Council `>= council.min_score`)
     together with any CI failures. After the push (via Draft demotion when Draft
     CI exists), reply with the fixing commit SHA and what changed, and resolve
     the thread; or
   - **Decline:** reply with evidence (file and line, the code that already handles
     the case, or why it is out of the approved scope, proposing a follow-up issue
     where useful), then resolve the thread. A decline never pushes.

   Never resolve a thread without a reply.
4. **Human reviewer threads (Gate 2 PR UAT feedback).** Never reply to, resolve or
   dismiss them without explicit human direction. Summarise them for the human. A
   human review that requests changes sets `pr.status: changes_requested`, and its
   fixes go through the Ready-stage PR repair path (Implementer -> Reviewer ->
   Council `>= council.min_score`, demoting to Draft when Draft CI exists) once the
   human confirms what they want.

## Merge policy

The hard rule for both modes: **never use `--admin`**, never bypass or disable
branch protection, never dismiss reviews, never turn off required checks, and never
merge a head other than `pr.head_sha`.

Separate **Gate 2 UAT / re-review handoff eligibility** from **merge eligibility**:

1. **Gate 2 handoff eligibility (`yolo: false`):** the PR is ready to hand to (or
   hand back to) the human when it is ready for review (`pr.draft: false`), CI is
   green on `pr.head_sha`, every `required_review_bots` login has reviewed that
   head, every review-bot thread is resolved, and every automated/verifiable
   acceptance-criteria checkbox on landed issues linked by `Closes #N` is checked
   (re-read live via `gh issue view <number> --json body` per
   [acceptance-criteria checkboxes](@/skills/planning/dreamwork/resources/manual/issues.md#acceptance-criteria-checkboxes)).
   - Explicitly planned **human-only** checkboxes (real devices, physical actions,
     taste checks that Gate 2 UAT exists to verify) may remain unchecked at
     handoff and are listed prominently in the handoff message. Any unexpected or
     non-human-only unchecked checkbox still pauses handoff (`pr.status:
     changes_requested`) so it is reported before UAT.
   - When returning after addressing confirmed human `CHANGES_REQUESTED`
     feedback, pushing a repair does not clear the human's review on GitHub:
     still notify the human (`pr.status: awaiting_merge`, unwatched) once the
     repaired head is CI-green and bot-clean so they can re-review and clear their
     review, while keeping merge blocked until their review is updated.
2. **Merge eligibility (`--yolo`, or before final merge):** requires every Gate 2
   handoff condition **plus** zero unresolved task-list checkboxes on every linked
   issue (including human-only items, verified or explicitly waived and recorded
   as a decision) **and** no active human `CHANGES_REQUESTED` review. If any
   unchecked checkbox or human `CHANGES_REQUESTED` review remains, do not merge or
   enable auto-merge: unwatch, set `pr.status: changes_requested` (or
   `awaiting_merge` when awaiting human re-review after a repair), and notify the
   human with each remaining item.

Then:

- **Default (`yolo: false`, Gate 2: PR UAT).** Set `pr.status: awaiting_merge` and
  run status `awaiting_merge`, unwatch, and notify the human with the PR link, the
  check and review-bot summary, the UAT checklist highlights (including any
  human-only checkboxes awaiting verification), any human threads or pending
  re-reviews, and, when the run has a Milestone, its status (open and closed issue
  counts). The human performs UAT on the PR, approves and merges.
- **`--yolo` (`yolo: true`, opts out of Gate 2).** Only when **merge eligibility**
  above holds (zero unresolved checkboxes on linked issues and no open human
  `CHANGES_REQUESTED` review), perform a fresh normal merge with
  `pull_request_merge`, passing `auto: false`, `expectedHeadSha: pr.head_sha` and
  the project's `pr_merge_method` (or the repository default). If GitHub cannot
  merge yet, keep watching and merge this way once it can. GitHub checks
  `expectedHeadSha` when auto-merge is enabled, not when it later merges, and
  required checks plus approval of the most recent push do not stop a foreign
  head from merging while its review bots or other checks are still pending. So
  enable auto-merge (`auto: true`, or `gh pr merge --auto`) only when every linked
  issue's checkboxes are already resolved (or waived) and branch protection or
  rulesets enforce the complete head-readiness policy on any head GitHub could
  merge: every check Dreamwork gates on required, every required review bot's
  review required, and conversation resolution required. Record that evidence as a
  decision and keep the watch until it merges. Otherwise keep using the fresh
  normal merge guarded by `expectedHeadSha`.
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
   not the default branch, or a repository rule blocked closure over an unchecked
   task-list item), report it (including any remaining unchecked checkboxes) and
   ask the human for explicit permission before closing it with
   `set_issue_state`, citing the merged PR. Standing authority closes issues only
   under `close_on_landing` (see [autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md)).
3. Milestone: if `run.json` `milestone` is `null`, skip this step. Otherwise read
   its open issue count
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

On `stop <run-id>` during PR delivery, disable any armed auto-merge
(`gh pr merge <n> --disable-auto`) and unwatch before marking the run `paused`.
After an explicit `resume`, rearm the watch and repeat every readiness check on the
current head before merging or enabling auto-merge again.

A `pr` with `number: null` means no PR exists yet: `resume` repeats
[opening the PR](#opening-the-pr) from the first step not recorded as done,
fetching and pinning the base again, and never pushes before the inventory in
step 5 is settled.

`status` only reports: it describes what GitHub shows (for example "merged on
GitHub; `resume` will finish closure") and never changes `run.json`, issues,
milestones or watches, and never pushes, replies, resolves or merges. `resume`
reconciles:

- **Merged** while the thread was not watching, whoever merged it (a human under
  `yolo: false`, or GitHub auto-merge under `yolo: true`) and whatever the
  `closing_policy`: set `pr.status: merged` and run status `merged`, then run
  [after merge](#after-merge) steps 2 to 4. Step 3 keeps its rules: skip it when
  the run has no Milestone, close an all-closed Milestone under `yolo: true`, and
  otherwise report and offer to close it.
- **Closed without merge:** set `pr.status: closed`, unwatch, keep the run
  `paused`, and ask the human whether to reopen, replace or abandon delivery. Never
  reopen it unasked.
- **Still open:** reconcile `pr.head_sha`, `pr.draft` (from GitHub's `isDraft`),
  checks and threads with GitHub, rearm `watch_pull_request` if
  `pr.watch_active` was true and the PR is not waiting on the human, and continue
  in the [draft stage](#draft-stage) or [ready stage](#ready-stage) that `pr.draft`
  names.

