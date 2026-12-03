+++
title = "verification"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Verification planning

This manual is for the Architect writing the gate plan. Children follow the
execution rules in the [child contract](@/skills/planning/dreamwork/resources/manual/child-contract.md).

## Gate plan

Write `gates.json` in the run's local state, beside `plan.md`, from the project
contract and each issue's acceptance criteria. The skill supplies no default commands. Per gate record:

- `id`, `required`, and the acceptance criteria it proves;
- `tier`: `per_issue` or `final` (see [gate tiers](#gate-tiers));
- `command` as an argument array, `cwd` relative to the checkout root, and
  non-secret `environment`;
- `run_by`: any of `implementer`, `reviewer`, `run_verification`;
- `source`: the `AGENTS.md` heading or document the rule came from;
- generated inputs and services it needs (see preflight inventory).

Every acceptance criterion maps to at least one gate, a captured visual artifact, or
a PR UAT checklist item. Never mark a gate optional to get it passing; weakening or
removing a gate is Tier C.

## Automate before asking the human

The human should see only what agents cannot judge. For each issue:

- **Full journeys.** For UI and workflow changes, gates or scripted checks cover
  entering the feature, leaving it, and doing something useful in the destination,
  across every adapter or transport the change touches. API success and matching
  text do not prove navigation works.
- **Visual capture.** Plan which UI states the Implementer captures (screenshots or
  recordings, with viewport, scale and theme recorded) so the council can review
  design and UX acceptance.
- **Substitutes.** Where the project approves one (for example a virtual
  authenticator or a device emulator), plan the automated substitute and keep the
  real human-only check in the PR UAT checklist.
- **Fixtures.** Fixtures must include every real prerequisite. A diagnosis about
  fixture state needs the actual request and stored state captured first.

## Preflight inventory

Before approval, inventory what the planned gates need so gaps surface before an
expensive build:

- **tools**, with versions where the project constrains them;
- **generated inputs**: path, consuming gates, and the approved preparation command
  that builds them from committed sources (existence alone does not prove freshness);
- **services**: startup, readiness, isolation settings (ports, state directories),
  teardown, and which gates use them;
- **evidence inputs** a gate consumes, split by where they live:
  - repository files, by repository-relative path and the commit or tree they are
    read at, inspected inside the child's own checkout;
  - local-state files (plan, scopes, gate plan, earlier receipts), by canonical
    `.agents/dreamwork/<run-id>/...` path and SHA-256. They live only in the source
    checkout, so children verify them at the absolute paths in their brief, never
    inside their own worktree;
- **access**: secrets, sign-ins and devices, settled while the human is present
  (autonomy manual);
- **PR UAT checklist items**: any human-only checks (real devices, physical actions,
  taste) that belong in the pull request's UAT checklist.

Preparation runs only through approved commands and never authorises dependency,
tooling or product changes outside scope.

## Gate tiers

Split the gate plan into two tiers from the project contract:

- **`per_issue`**: fast checks scoped to each issue's change type as `AGENTS.md`
  defines it, such as targeted tests, type checks, or documentation and schema
  checks. Implementers and Reviewers run them on every candidate (`run_by`
  `implementer` and `reviewer`).
- **`final`**: full test suites, full builds and repository-wide hooks. Stage 5
  final merged sweep runs them once at the run-branch head before landing, and
  they run again on any new head before a PR push (a landing rebase or a CI or
  review-bot repair).

`run_by` stays authoritative: a `per_issue` gate the project also wants on the
combined tree lists `run_verification` too, and a project that requires a full
suite on every change lists it for `implementer` and `reviewer`. A gate record
that omits `tier` stays valid: `run_by` alone decides who runs it. Reuse an issue's
gate evidence only where the project allows it for an unchanged tree.

## Evidence sufficiency

- A required gate passes only with a reliable zero exit code on the matching
  revision and a hashed log.
- Live gates must show they exercised their prerequisites. A silent skip or zero
  tests run is not a pass; use the project's enforcement setting where one exists.
- Shared-resource tests must isolate or serialize so leftover work cannot affect
  later checks.
- Human observations on the PR are recorded verbatim at Gate 2; agent screenshots
  support Reviewer and Council verification but never replace human-only checks.

