+++
title = "council"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Council

The council is two or three read-only reviewers from different model families. It
runs at four points: plan review before Gate 1, final review of each issue's
candidate (and any behaviour-changing Stage 5 `sweep_repair`), PR repairs
(always for Ready-stage Copilot/CI/human PR repairs, and for Draft-stage CI
repairs when a fix changes product behaviour or needs a Tier B amendment), and
Tier B amendment review. Per-issue repair rounds in between and non-behavioural
Draft-stage CI or sweep repairs use the single Reviewer, which keeps cost down.

## Dispatch

- One `delegate_task` per seat (`role: "review"`), each with that seat's first
  available target. Unconstrained seats and seats targeting different backends
  dispatch together in the same turn. Seats whose effective target matches the
  same constrained backend honour its `max_concurrent`, `exclusive_model` and
  model-affinity rules (see
  [configuration](@/skills/planning/dreamwork/resources/manual/configuration.md#backend-scheduling)): dispatch a seat matching
  `last_loaded_model` first and let it run to completion (draining other ready
  work on that model) before swapping to the next model's seat, rather than
  flapping between models in parallel.
- Plan and amendment reviews read git-ignored local-state files in the source
  checkout through the absolute paths in each seat's brief (they are never
  committed), and may use `isolation: "shared"`.
  Final and PR repair reviews use `isolation: "worktree"` so a seat can switch its
  own checkout to the candidate and run targeted checks.
- Each seat gets the [council brief](@/skills/planning/dreamwork/resources/manual/role-briefs.md#council-member) for its review
  type, the [child contract](@/skills/planning/dreamwork/resources/manual/child-contract.md), and the evidence listed below. Seats
  do not see each other's output in the same round.
- If a seat's targets are all unavailable, continue with the rest when at least
  `council.min_seats` respond, and record the missing seat. For plan review the human
  is present, so tell them and let them decide. Below the minimum, park the affected
  issue (or, for Tier B, treat the amendment as Tier C; for a PR repair, pause PR
  delivery and notify the human).
- Every round is a fresh `delegate_task`. Never continue a seat's earlier thread for
  a new round.

## Evidence per review type

- **Plan (`plan`):** the proposal snapshot under `proposals/<proposal_hash>/` with
  its `proposal_hash`, plus the plan, scope, gate plan, draft or selected GitHub
  issues and research.
  Questions: does scope cover every user journey end to end? Is each issue small
  enough to review? Are acceptance criteria testable? Do gates prove them? Which
  human-only checks could be automated? What is missing, risky or scope creep?
- **Final (`final`):** the exact candidate commit and tree; the base; the issue and
  acceptance criteria (or, for a behaviour-changing Stage 5 `sweep_repair` with
  `issue_id: "run"`, all staged issues, the reconciled captured-branch diff base,
  the combined scope and the sweep findings addressed); scope and boundaries;
  Tier A decisions to ratify; the latest Reviewer receipt on this exact candidate,
  with its gate results as supplied evidence; Implementer receipts; captured
  screenshots or recordings; the finding history, including disputes. Seats judge
  correctness, acceptance, design and UX acceptance where the issue has UI, test
  sufficiency, and whether supplied evidence really shows what it claims. They do
  not rerun the full gate suite.
- **PR repair (`pr_repair`):** covers every Ready-stage PR repair and any
  behaviour-changing Draft-stage CI repair (`issue_id: "pr"`). Inputs: the exact
  repair candidate commit and tree; the prior PR head (`pr.head_sha`); affected
  issue IDs and acceptance criteria; the PR-level repair scope; the verified
  review-bot threads (such as Copilot), Draft or ready-stage CI failures or human
  PR change requests that triggered the pass; the latest Reviewer receipt and
  final-gate results on this exact candidate; Implementer receipt; and any
  disputes. Seats judge whether every targeted finding is genuinely fixed without
  regressions, whether tests and evidence are sufficient, and whether the combined
  diff stays within scope. They do not rerun the full gate suite.
- **Amendment (`amendment`):** the amendment proposal under `amendments/`, its
  reason and evidence, the approved plan (verified against `approval_hash`), and
  the current candidate.

## Verdicts and findings

Each seat returns a receipt with `status` `accepted` or `changes_requested`, a
score out of 10 under `extensions.score`, and findings. Each finding is `blocking`
or `suggestion`, with a stable ID, location, evidence, the requirement it affects
and a resolution condition. Suggestions and scope expansions never block.

- **Do not wait idle.** As each seat returns, check its findings against the code
  and evidence, merge duplicates across seats, and assign each new finding a
  canonical `C` ID, recording every source seat and its provisional ID. Later rounds
  reuse canonical IDs. Then prepare the repair brief. Do not dispatch the repair
  until every seat in the round has returned or failed.
- **Validate claims.** Check cited commands, paths and test names against raw logs
  and the candidate. A seat's claim that is wrong about evidence is recorded as a
  reliability observation; its code findings still get checked on their merits.
- **Fight scope creep.** Requests beyond the approved acceptance criteria become
  suggestions or follow-up issue proposals in the PR summary (or pause report if
  issues parked), not blocking findings. Record each one you reclassify and why.

### Passing rules by review type

Let `min_score` be `council.min_score` from the approved config snapshot (default
`9` when omitted).

- **Plan review:** passes when every responding seat returns `accepted` with no open
  blocking finding. Scores are recorded and shown to the human at Gate 1, not
  gating, so the human can judge plan trade-offs directly.
- **Final review and PR repair review:** passes only when every responding seat (at
  least `council.min_seats`) returns `accepted`, zero open blocking findings, and a
  numeric score of at least `min_score` (default `9/10`).
  - Any seat that scores below `min_score` must return `changes_requested` with at
    least one concrete, in-scope blocking finding stating what prevents the
    candidate from reaching `min_score`. It must never invent out-of-scope demands
    just to withhold a passing score.
  - A receipt that returns `accepted` with `extensions.score < min_score` (or with a
    missing or non-numeric score) does not pass: treat it as an incomplete handoff
    and ask that seat once to supply either a passing score or concrete in-scope
    blocking findings before consuming it.
- **Amendment review:** passes when every responding seat (at least
  `council.min_seats`) returns no blocking objection. Scores are not gating.

## After a failed round

Blocking findings (including findings backing a sub-`min_score` verdict) go to the
Implementer as a repair round (starting from the latest candidate commit, never
resetting back to an unadvanced run or PR head and discarding prior fixes). A
fresh single Reviewer verifies the fixes and reruns invalidated gates on the new
candidate (diffing against the original task base), then the next council round
reviews that candidate.

- For per-issue final review, stop at `workflow.max_council_rounds`; open blocking
  findings or sub-`min_score` scores then park the issue as not converged.
- For a behaviour-changing Stage 5 `sweep_repair` (`final`, `issue_id: "run"`),
  each `sweep_repair_round` resets `sweep_council_round` to `0` in `run.json`.
  Each council dispatch reserves `sweep_council_round` (bounded by
  `workflow.max_council_rounds`); council-driven re-repairs stay within that same
  `sweep_repair_round`. On exhaustion, pause before landing and notify the human
  with full evidence.
- For a PR repair (`pr_repair`, `issue_id: "pr"`, whether Ready-stage or
  behaviour-changing Draft-stage), each `pr.ci_repair_round` pass resets
  `pr.ci_council_round` to `0` in `run.json` (see
  [records](@/skills/planning/dreamwork/resources/manual/records.md#counters-and-findings)). Each council dispatch reserves
  `pr.ci_council_round` (bounded by `workflow.max_council_rounds`). Council-driven
  re-repairs (Implementer fix -> fresh Reviewer -> next council round) stay within
  that same `pr.ci_repair_round` rather than consuming another repair pass. When
  `pr.ci_council_round` is exhausted, set `pr.status: changes_requested`, unwatch
  and notify the human with full evidence.

## Disputes

An Implementer may dispute a council finding with a technical argument and evidence.
The next round shows every seat the finding, the dispute and the evidence. The
finding is withdrawn if the seat that raised it withdraws it, or if every other
responding seat (at least two) refutes it with evidence. Otherwise it stays open.
Reviewer disputes escalated to the council follow the same rule, with the council
seats deciding in place of the Reviewer. The Architect never decides a dispute.

## Score table

Record per issue, per PR repair pass, and per review type. Use the seat's `name`,
and add the actual model when a fallback served the seat.

```markdown
## Council review: <issue ID or PR repair>

Rounds: 2

| Seat | Round 1 | Round 2 |
| --- | --- | --- |
| Claude Opus | 7/10 | 9/10 |
| GPT Sol | 8/10 | 10/10 |
| Gemini Carbon (served by fallback X) | 7/10 | 9/10 |
```

Write `no score` when a seat gave none and `unavailable` when it did not respond.
Never invent a score. The tables go into the Dreamwork PR summary in the pull
request description (and into the pause report if any issue parks before landing).

