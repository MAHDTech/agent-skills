+++
title = "autonomy"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Autonomy between the gates

Plan approval grants standing authority for the run. The Architect uses it to keep
work moving while the human is away, records every use, and pauses before landing
or opening a PR if anything falls outside approved authority. The human can still
message mid-run, and an explicit message can settle a Tier C item early, but the run
never waits for one.

## Standing authority

Gate 1 approval grants, for this run only:

- the Tier A and Tier B decisions below, the approved fallbacks and budgets;
- scoped GitHub Issue and Milestone writes for the approved selection (see
  [issues](@/skills/planning/dreamwork/resources/manual/issues.md)): create the approved Milestone and issues, set their
  Milestone, labels and `blockedBy` links, write the approved `### Files`,
  `### Owns` and `### Dependencies` body sections, apply and remove `active_label`
  and `parked_label`, and link issues to the thread;
- after all selected issues pass Reviewer + Council (`>= council.min_score`) and the
  Stage 5 final merged sweep passes (or after explicit human approval of a partial
  subset when any issue parked): land onto `captured_branch`, remove `active_label`,
  tick verified Markdown acceptance-criteria checkboxes (`- [ ]` to `- [x]`) in
  landed issue bodies while preserving all other body text verbatim (see
  [acceptance-criteria checkboxes](@/skills/planning/dreamwork/resources/manual/issues.md#acceptance-criteria-checkboxes)),
  post one landing summary comment per landed issue, close landed issues under
  `closing_policy: close_on_landing` only after Gate 2 human acceptance (or under
  `--yolo` when zero unresolved checkboxes remain), and close a Milestone only
  when every issue in it is closed and the human or `--yolo` authorises it (see
  [sweep and landing](@/skills/planning/dreamwork/resources/manual/uat.md));
- PR delivery through Gate 2: push `pr.head_branch` (after verifying no unreviewed
  commits are included), open the Draft PR, run Draft CI repairs, promote to Ready
  once Draft CI is green, run Ready-stage CI and review-bot (Copilot) repairs
  (demoting back to Draft before pushing whenever Draft CI exists), and reply to and
  resolve verified review-bot threads (see [pull request](@/skills/planning/dreamwork/resources/manual/pull-request.md)).

Gate 1 never grants merging the PR (unless `--yolo` was explicitly requested),
touching human reviewer threads without human direction, force-pushing, releases or
any other publication.

`--yolo` (persisted as `yolo: true` in `run.json`, surviving `resume`) explicitly
opts out of Gate 2 (human PR UAT) and authorises a normal merge or GitHub auto-merge
once the PR is Ready, CI is green, required review bots have reviewed the current
head, every review-bot thread is resolved and linked issue checkboxes are resolved
(see [merge policy](@/skills/planning/dreamwork/resources/manual/pull-request.md#merge-policy)). It never authorises `--admin`,
bypassing branch protection, dismissing reviews or force-pushing. When protection
still needs a human approval, the run notifies the human and stops there.

## Front-load human inputs

Most mid-run stops in practice come from things planning could have caught. Before
Gate 1, settle:

- secrets, sign-ins and external access the gates need (request them through the
  host secret tool while the human is present);
- branch precondition: confirm `captured_branch` is not `pr_base_branch` (or agree
  on the feature branch to open the PR from) so PR delivery does not stop mid-run;
- device, browser and GPU availability for every planned check;
- which human-only checks can use an approved automated substitute, and which go
  into the PR UAT checklist;
- open product decisions. Write the recommended default into the plan so approval
  covers it.

## Decision tiers

| Tier | Covers | Who decides | Record |
| --- | --- | --- | --- |
| A | Adding paths inside an issue's declared boundaries; choices the plan left open that stay inside its acceptance criteria and non-goals | Architect | Decision log; final council ratifies |
| B | Paths outside declared boundaries but serving the approved goal; new dependencies; schema or migration changes; touching a security, auth or tenancy boundary; changing a gate's command without weakening it | Architect proposes, council approves before dispatch | Amendment record with council receipts |
| C | Changing goal, acceptance criteria or non-goals; adding or dropping issues; weakening or removing a gate; raising a budget; a config change beyond listed fallbacks; destructive or irreversible operations (including deleting GitHub issues or milestones); credential authority; merging without `--yolo`, force-pushing, releases, or remote publication beyond the approved PR | Human only | Parked; pauses before landing/PR with evidence and options |

Classify conservatively: when unsure between tiers, use the higher one.

Tier A ratification: the final council sees each Tier A decision for the issue. A
seat that rejects one raises a blocking finding; the fix goes through normal repair.

Tier B approval: dispatch an amendment council (see [council](@/skills/planning/dreamwork/resources/manual/council.md)). It
passes when every responding seat (at least `council.min_seats`) returns no
blocking objection. Otherwise rework the proposal once; a second rejection makes it
Tier C.

## Fallbacks and budgets

- **Model fallback.** On an infrastructure failure of a target (quota, outage,
  startup failure), reserve an infrastructure recovery attempt and use the next
  target in that role's or seat's list, following
  [records](@/skills/planning/dreamwork/resources/manual/records.md#infrastructure-recovery). Evaluate `backends` against that
  fallback target before dispatching so a mid-run fallback onto a constrained
  backend honours its `max_concurrent`, `exclusive_model` and model-affinity rules
  while unconstrained work continues in parallel. A list with no remaining target
  parks the affected work.
- **Repair extension.** When an issue exhausts `max_repair_rounds`, grant
  `repair_extension_rounds` once if all hold: open blocking findings strictly
  decreased across the last two review rounds, no verified finding reopened, and the
  remaining work needs no Tier B or C decision. Record the evidence. Otherwise park
  as not converged.
- **Disputes.** A Reviewer finding disputed in two consecutive rounds goes to the
  council, whose dispute rule decides it. A dispute still open after
  `max_council_rounds` parks the issue and goes to the pause handoff with each
  side's evidence and the Architect's recommendation.

## Parking

Parking stops work on one issue without stopping independent issues:

1. Let the current writer finish its turn or cancel it with `task_cancel`; stop its
   owned services.
2. Preserve the worktree, branch, receipts and evidence.
3. Record the issue as `parked` with a reason (`not_converged`,
   `needs_human_decision`, `infrastructure_exhausted`, `missing_prerequisite`,
   `missing_access`), the evidence, the exact question for the human and the
   Architect's recommendation. Update its GitHub issue labels as the
   [issues](@/skills/planning/dreamwork/resources/manual/issues.md) manual prescribes for parked issues, without commenting.
4. Mark issues that depend on it `blocked_by_parked`. Their GitHub labels stay
   unchanged while they wait; if the run ends without landing them, they follow the
   rule for issues that do not land in the
   [issues](@/skills/planning/dreamwork/resources/manual/issues.md#issues-that-do-not-land) manual.
5. Continue independent issues. When nothing runnable remains, pause on the run
   branch before landing or opening a PR and notify the human with all parked
   items, evidence, options and recommendations (see [sweep and landing](@/skills/planning/dreamwork/resources/manual/uat.md)).
   Do not land or open a PR until the human either unblocks the parked issues or
   explicitly approves shipping the completed subset.

Resuming a parked issue after the human answers starts a fresh review cycle on the
preserved candidate. Counters are never reset.

## Decision log and progress

Append every Tier A and B decision, fallback, extension, park and dispute
escalation to the run's local decision log (see [records](@/skills/planning/dreamwork/resources/manual/records.md)) with the
evidence and reason. Tier B amendments and their council receipts stay in the
local amendments directory. Neither is committed to Git: the Dreamwork PR summary
carries the key Tier A and B decisions to GitHub, and any parked items reach the
human in the pause handoff.

Keep a short local `status.md` current at each milestone (dispatch, backend queue
waits, handoff, review verdict, staging, park, sweep, landing, PR stage) so `status`
and a returning human see progress without asking. When the Ready PR is awaiting human UAT/merge, or when
the run pauses because an issue parked, notify the human through the host's
notification mechanism if one exists; otherwise the turn's final message is the
notification.

