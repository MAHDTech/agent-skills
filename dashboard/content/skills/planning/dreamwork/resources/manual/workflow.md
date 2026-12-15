+++
title = "workflow"
[extra]
skill = false
category = "planning"
mermaid = true
skill_name = "dreamwork"
+++

# Dreamwork workflow diagram

End-to-end flow of a Dreamwork run from planning through Gate 1 approval, isolated
issue execution, final merged sweep, Draft-first PR delivery, review-bot resolution
and Gate 2 human PR UAT.

```mermaid
flowchart TD
    Start(["Human starts Dreamwork in T3 Code worktree"])
    Plan["1. Plan: config, project contract, GitHub selection, parallel research"]
    PlanCouncil["2. Council plan review: fix blocking findings, record score table"]
    Gate1{"HUMAN GATE 1: Approve proposal (approval_hash)?"}
    RevisePlan["Revise plan (new proposal snapshot)"]
    WriteGH["Write approved Milestone, issues, labels and blockedBy to GitHub"]
    KindCheck{"Run kind?"}

    AuditWork["Audit: Researchers write report, Reviewer and Council verify"]
    AuditGate2(["HUMAN GATE 2: Deliver audit report and optional follow-up issues"])

    CreateRunBranch["Create run branch dreamwork/run-id at base_commit"]

    subgraph IssueLoop ["4. Per-issue loop (parallel along blockedBy, isolated T3 worktrees)"]
        Implement["Implementer in fresh worktree (scoped edits, per_issue gates, visuals)"]
        Review["Fresh Reviewer in worktree (gates and diff review)"]
        ReviewPass{"Reviewer accepted?"}
        Repair["Implementer repair round"]
        IssueCouncil["Final Council (2-3 model families, per-seat score >= min_score)"]
        CouncilPass{"All seats accepted and score >= min_score?"}
        BudgetCheck{"Within repair and council budgets?"}
        ParkIssue["Park issue (update labels, mark dependents blocked_by_parked)"]
        Stage["Stage accepted commit on dreamwork/run-id (ff or verified rebase)"]
    end

    ParkedCheck{"Any issue parked?"}
    PauseParked["Pause on dreamwork/run-id and notify human (unblock or approve subset)"]
    HumanUnblock{"Human decision?"}
    StopAbandoned(["Run paused or abandoned"])

    FinalSweep["5. Final merged sweep on dreamwork/run-id (final gates + cross-issue Reviewer)"]
    SweepPass{"Sweep passed?"}
    SweepRepair["Implementer sweep_repair + fresh Reviewer (+ Council if behavioural)"]

    Land["6. Land: ff captured_branch, tick verified checkboxes, post issue summary comments"]
    ClosingCheck{"closing_policy?"}
    CloseOnLandingDone(["HUMAN GATE 2 (or --yolo): Direct delivery acceptance and issue closure"])

    OpenDraft["7. Push pinned head and open Draft PR (with UAT checklist and council scores)"]
    HasDraftCI{"Draft CI workflows trigger?"}
    WaitDraftCI["Wait for Draft CI checks (watch_pull_request)"]
    DraftCIPass{"Draft CI green?"}
    DraftCIRepair["Draft CI repair: Implementer + fresh Reviewer (stay Draft, push)"]

    PromoteReady["Mark PR Ready for review (pr.draft = false)"]
    WaitReady["Wait for ready-stage CI and required review bots (e.g. Copilot)"]
    ReadyClean{"Ready CI green and zero verified bot findings?"}
    BotRepair["Batched Ready repair: Implementer + Reviewer + Council (>= min_score)"]
    DemoteCheck{"Draft CI exists?"}
    DemoteDraft["Demote PR back to Draft and push once"]
    PushReady["Push batched fix while Ready"]

    YoloCheck{"--yolo enabled?"}
    Gate2PR(["HUMAN GATE 2: PR UAT, approval and merge on Ready PR"])
    HumanChanges{"Human verdict?"}
    YoloMerge["Normal merge or guarded auto-merge (never --admin)"]
    PostMerge(["After merge: verify issues closed, check Milestone, mark completed / partial"])

    Start --> Plan
    Plan --> PlanCouncil
    PlanCouncil --> Gate1
    Gate1 -- "Changes requested" --> RevisePlan
    RevisePlan --> PlanCouncil
    Gate1 -- "Approved" --> WriteGH
    WriteGH --> KindCheck

    KindCheck -- "Audit" --> AuditWork
    AuditWork --> AuditGate2
    KindCheck -- "Delivery" --> CreateRunBranch
    CreateRunBranch --> Implement

    Implement --> Review
    Review --> ReviewPass
    ReviewPass -- "No" --> BudgetCheck
    ReviewPass -- "Yes" --> IssueCouncil
    IssueCouncil --> CouncilPass
    CouncilPass -- "No" --> BudgetCheck
    BudgetCheck -- "Yes" --> Repair
    Repair --> Review
    BudgetCheck -- "Exhausted / Tier C" --> ParkIssue
    CouncilPass -- "Yes" --> Stage

    Stage --> ParkedCheck
    ParkIssue --> ParkedCheck

    ParkedCheck -- "Yes" --> PauseParked
    PauseParked --> HumanUnblock
    HumanUnblock -- "Unblock parked" --> Implement
    HumanUnblock -- "Approve partial subset" --> FinalSweep
    HumanUnblock -- "Abandon" --> StopAbandoned
    ParkedCheck -- "No" --> FinalSweep

    FinalSweep --> SweepPass
    SweepPass -- "No" --> SweepRepair
    SweepRepair --> FinalSweep
    SweepPass -- "Yes" --> Land

    Land --> ClosingCheck
    ClosingCheck -- "close_on_landing" --> CloseOnLandingDone
    ClosingCheck -- "pr_merge (default)" --> OpenDraft

    OpenDraft --> HasDraftCI
    HasDraftCI -- "No" --> PromoteReady
    HasDraftCI -- "Yes" --> WaitDraftCI
    WaitDraftCI --> DraftCIPass
    DraftCIPass -- "No" --> DraftCIRepair
    DraftCIRepair --> WaitDraftCI
    DraftCIPass -- "Yes" --> PromoteReady

    PromoteReady --> WaitReady
    WaitReady --> ReadyClean
    ReadyClean -- "No (fix verified issues)" --> BotRepair
    BotRepair --> DemoteCheck
    DemoteCheck -- "Yes" --> DemoteDraft
    DemoteDraft --> WaitDraftCI
    DemoteCheck -- "No" --> PushReady
    PushReady --> WaitReady

    ReadyClean -- "Yes" --> YoloCheck
    YoloCheck -- "No (default)" --> Gate2PR
    YoloCheck -- "Yes" --> YoloMerge
    Gate2PR --> HumanChanges
    HumanChanges -- "Changes requested" --> BotRepair
    HumanChanges -- "Approved and merged" --> PostMerge
    YoloMerge --> PostMerge
```

## Key guardrails shown in the flow

- **Human only at the start and end:** Gate 1 approves scope, budgets and autonomous
  delivery through Draft-to-Ready PR creation; Gate 2 is human UAT, approval and
  merge on the Ready, CI-green, bot-clean PR (or report delivery for audits).
- **No partial landing or wasted bot scans:** if any issue parks mid-run, Dreamwork
  pauses on `dreamwork/<run-id>` before landing or opening a PR.
- **Draft-first CI protection:** Draft CI must pass before marking Ready, and any
  Ready-stage fix demotes back to Draft before pushing whenever Draft CI exists,
  so review bots such as Copilot never burn tokens scanning a broken build.
- **Strict quality bar:** per-issue final reviews and Ready-stage PR repairs
  require independent Reviewer acceptance plus every responding Council seat
  scoring at least `council.min_score` (default `9/10`).
- **Backend-aware scheduling:** unconstrained (cloud) targets run at full
  parallelism; targets matching a named entry in `backends` (such as a local
  llama-swap host) dynamically honour `max_concurrent`, `exclusive_model` and
  model-affinity draining on the effective target within the run.

