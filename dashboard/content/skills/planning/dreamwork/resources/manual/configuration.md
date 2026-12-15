+++
title = "configuration"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Configuration

Configuration holds the user's model preferences and workflow budgets. It holds no
project facts: paths, gates, services, issue conventions and UAT launch belong to
the [project contract](@/skills/planning/dreamwork/resources/manual/project-contract.md).

## Resolution

1. A config path named in the request.
2. Otherwise the project file `.agents/dreamwork.json` in the initiating repository,
   layered over the user file `~/.agents/dreamwork.json`. Either may be absent.
3. If neither exists, run the [onboarding wizard](#onboarding-wizard) before
   dispatch.

Layering replaces whole entries: a project file that defines `roles.implementer`
replaces the user's `roles.implementer`; one that defines `council` replaces the
whole council; each `workflow` key replaces only that key; and each named entry
under `backends` replaces only that backend name (so a project file overriding
roles or adding a project-specific backend keeps user-defined backends). The
result is the effective config. Snapshot it as `config.json` in the run's local
state. It is one of the four proposal files covered by `approval_hash` (see
[records](@/skills/planning/dreamwork/resources/manual/records.md#approval-identity)), so that snapshot, not the live files,
governs the run.

## Schema (`version: 5`)

- `version`: integer `5`.
- `backends`: optional object mapping nonempty backend names (for example
  `"local-gpu"`, `"gpu-2"`) to shared backend pool definitions. Omitted or `{}`
  means every target is unconstrained and runs at full parallelism. Each named
  backend runs independently of other backends and accepts:
  - `max_concurrent`: optional integer of at least `1` (default `1`). Limits how
    many child tasks whose effective target matches this backend may run at once
    within a run.
  - `exclusive_model`: optional boolean (default `true`). When `true`, every
    active task on this backend must share the same normalized model ID so
    single-model hosts (such as llama-swap) never thrash loading and unloading
    models.
  - `match`: nonempty list of matcher objects, each with `providerInstanceId`
    (nonempty string) and optional `model_prefix` (nonempty string), `models`
    (nonempty list of nonempty strings), and/or `options` (object of string or
    boolean values). A target matches a rule when `providerInstanceId` equals the
    rule's value, `model` starts with `model_prefix` (when set) and appears in
    `models` (when set), and every key in `options` equals the target's effective
    option value (using the default reported by `orchestrator_capabilities` when
    the target omits that option). When a rule sets `model_prefix`, stripping that
    prefix yields the normalized backend model ID (otherwise the full `model`
    string is used), so the same model exposed through different provider
    instances normalizes to one loaded model. Reject unknown keys inside `backends`
    or `match`, empty `match` lists, and any target matching more than one named
    backend.
- `roles.researcher`, `roles.implementer`, `roles.reviewer`: each
  `{ "targets": [target, ...] }` with at least one target. Order is preference;
  later targets are pre-approved fallbacks.
- `council.seats`: two or three `{ "name", "family", "targets": [target, ...] }`.
  `family` is the model vendor or lineage (for example `anthropic`, `openai`,
  `google`), not the provider instance: one harness can serve several vendors'
  models. Every target in a seat must be from that seat's family, and no two seats
  share a family, so a fallback never collapses the council's diversity. `name`
  labels the seat in score tables.
- `council.min_seats`: integer from 2 to the number of seats. A final, PR repair or
  amendment council proceeds only with at least this many seats responding.
- `council.min_score`: optional integer from 1 to 10 (default `9` when omitted).
  Every responding seat must score at least `min_score` to pass a per-issue final
  review or a Ready-stage PR repair council review. Plan review stays
  blocking-findings plus score table for human judgment at Gate 1, and Tier B
  amendments stay binary (see [council](@/skills/planning/dreamwork/resources/manual/council.md)).
- A target is `{ "providerInstanceId", "model", "options" }`: nonempty strings and
  an object of string or boolean values matching `orchestrator_capabilities`. It maps
  directly to `delegate_task.target`. Provider instances name harness connections,
  not vendors.
- `workflow.max_parallel_issues`: integer of at least 1.
- `workflow.max_repair_rounds`: integer of at least 0, per issue, counting every
  product repair (reviewer, council, reconciliation edits beyond mechanical conflict
  resolution). Stage 5 sweep repairs (`sweep_repair_round`) and PR delivery
  repairs (`pr.ci_repair_round`) each keep a separate counter bounded by this same
  limit (see [records](@/skills/planning/dreamwork/resources/manual/records.md#counters-and-findings)).
- `workflow.repair_extension_rounds`: integer of at least 0. Extra rounds granted
  once per issue when the extension rule in [autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md) holds.
- `workflow.max_council_rounds`: integer of at least 1 per issue, per
  behaviour-changing Stage 5 sweep repair (`sweep_council_round`, reset at the
  start of each `sweep_repair_round`), and per PR repair pass
  (`pr.ci_council_round`, reset at the start of each new `pr.ci_repair_round`).
- `workflow.max_infrastructure_recovery_attempts`: integer of at least 0, per issue
  (per run for audits and planning tasks), separate from repairs.

Booleans are not integers. Reject unknown keys, missing fields, wrong types and
unsupported versions before dispatch.

Recommended: the Reviewer's model family differs from the Implementer's, and the
council includes at least one family used by neither.

## Backend scheduling

Backend rules protect swap-penalized or single-slot hosts without slowing down
cloud models:

- **Zero overhead for unconstrained targets:** any effective target that matches
  no entry in `backends` never queues or serializes; `workflow.max_parallel_issues`,
  parallel Researchers, parallel Council seats and parallel live pings run at full
  speed.
- **Evaluate the effective target at dispatch time:** check backend matching
  against the exact target about to be dispatched (primary or active fallback)
  before every `delegate_task`. If a cloud role or seat falls back to a target
  matching a constrained backend mid-run, that dispatch immediately honours the
  backend lock while healthy cloud tasks keep running in parallel.
- **Slot limit and model-affinity draining:** before dispatching onto a matched
  backend, reconcile its `active_tasks` in `run.json` against live T3 task state
  (see [records](@/skills/planning/dreamwork/resources/manual/records.md#live-state-runjson-version-4)). Queue the dispatch
  instead of launching it if `active_tasks` is already at `max_concurrent` or if
  `exclusive_model` is `true` and an active task uses a different normalized
  model. When a slot frees up and multiple tasks wait for that backend, dispatch
  queued tasks matching `last_loaded_model` first to drain same-model work before
  swapping. When swapping among several waiting models, prefer the model that
  advances the furthest-along stage (PR repair / final sweep / final council >
  reviewer > implementer > researcher).
- **Single-run scope:** backend scheduling coordinates all parallel dispatches
  within one Dreamwork run using repo-local `run.json`. Separate Dreamwork runs in
  different repositories stay isolated without shared lock files; avoid running
  two separate projects simultaneously against different models on the same
  `exclusive_model` backend.

## Validation and changes

Validate every target, including fallbacks, during planning. Use catalog search for
models absent from the short list. Map every configured primary and fallback target
against `backends` and reject any ambiguous match hitting more than one named
backend. Record unavailable targets in the plan; a role with no available target
blocks approval of work that needs it. Never validate the Architect against config.

Whenever two or more roles or council seats map to the same `exclusive_model: true`
backend, present a **Backend contention** summary at Gate 1 (warning only, never a
hard block):

- **Active-primary multi-model overlap:** warn which roles or council seats target
  different models on the same backend, confirm that Dreamwork will run them
  sequentially with model-affinity draining to prevent thrashing, and offer
  concrete suggestions (for example moving an overlapping role or seat to an
  available unconstrained cloud target, sharing one model where family diversity
  allows, or keeping both local and accepting one swap per batch).
- **Fallback-only overlap:** note concisely that active cloud primaries have zero
  contention and the backend lock activates only if fallbacks trigger.

Also check whether the Architect session's own inherited target
(`inheritedProviderInstanceId` and `inheritedModel` from
`orchestrator_capabilities`) matches an `exclusive_model: true` backend configured
with a different child model. If it does, warn the human during planning that each
Architect turn between children would force a model reload back (without blocking
or validating the Architect against config).

A listing in `orchestrator_capabilities` or the catalog does not prove the account's
runtime entitlements or quota: a listed model can still be disabled or out of
quota. Offer the human an optional live ping during onboarding, and optionally
again before Gate 1. It is one read-only `delegate_task` per role target and
council seat target they choose to check, with the prompt
`Reply with exactly: OK <provider>/<model>` and no file reads, edits or commands.
Unconstrained targets may ping in parallel. Targets matching a constrained backend
must honour that backend's `max_concurrent` and `exclusive_model` limits, grouped
and deduplicated by normalized model. If the chosen ping set spans two or more
distinct models on the same `exclusive_model: true` backend, warn about reload time
before dispatching and let the human choose: ping all sequentially, ping one model
on that backend (verifying host reachability without swapping), or skip that
backend. Record a target that errors or answers anything else as unavailable, as
for a failed catalog check, so the problem surfaces before dispatch.

Mid-run, switching to the next listed fallback follows the infrastructure rules in
[records](@/skills/planning/dreamwork/resources/manual/records.md#infrastructure-recovery). Any other change (a new model, new
options, a higher budget) is a Tier C decision: it parks affected work (pausing
before landing or opening a PR) or waits for an explicit user message. Config
changes never switch the Architect.

## Onboarding wizard

Run the wizard when the request names no config path and neither
`~/.agents/dreamwork.json` nor `.agents/dreamwork.json` exists. The user chooses
every value; the wizard only offers values that live capabilities support, and
uses [the example](config.example.json) for shape, never for names.

Before the first question, call `orchestrator_capabilities` and keep only
provider instances that are healthy and can run child tasks. For each, note its
short-list models and the exact option keys and valid values it reports. If the
user names a model outside the short list, confirm it and its options with
catalog search before accepting it. Never offer a provider instance, model, option
key or value that these checks did not return.

If the short lists show fewer than two distinct model families, search the model
catalog, or let the user name more models and validate them the same way, before
concluding. Only if the healthy provider instances still serve fewer than two
families is no valid council possible. Then stop the wizard, tell the user which
families are available, and ask them to enable or sign in to another provider.
Planning cannot
continue until a second family is available or the user supplies a config path.

Ask one step at a time. Give a recommended default at each step and wait for the
answer before moving on.

1. **Save location.** `~/.agents/dreamwork.json` (user-wide, recommended: every
   repository shares it) or `.agents/dreamwork.json` (project-local, layered over
   any user file as [resolution](#resolution) describes). If the user picks the
   project-local file and `git check-ignore .agents/dreamwork.json` shows it is not
   ignored, ask them to commit it or git-ignore it before Gate 1, so it never leaves
   an untracked file blocking the clean checkout execution needs.
2. **Roles.** For `researcher`, `implementer` and `reviewer` in turn, a primary
   target and optional fallbacks in preference order. Recommend a Reviewer from a
   different model family than the Implementer.
3. **Council.** Two or three `council.seats`, each from a distinct model family,
   with a `name`, a `family` and at least one target from that family, then
   `council.min_seats` (recommended: 2) and `council.min_score` (recommended: 9).
   Recommend at least one family used by neither the Implementer nor the Reviewer.
4. **Backends.** Ask whether any chosen targets (primary or fallback) share a
   swap-constrained or single-slot host (such as a local llama-swap backend). If
   none, set `"backends": {}`. Otherwise define each named backend with
   `max_concurrent` (default `1`), `exclusive_model` (default `true`) and `match`
   rules, and verify no target matches more than one backend.
5. **Workflow budgets.** Accept the `workflow` defaults from
   [the example](config.example.json) or customise each key within the schema's
   bounds.

Before assembling the document, offer the optional
[live ping](#validation-and-changes) on the chosen role targets and council seats
(following the backend rules above when constrained backends are configured),
so a disabled model or an exhausted quota surfaces while the user can still pick
another.

Assemble the complete `version: 5` document and validate it against the schema
above, rejecting unknown keys, missing fields, wrong types and ambiguous backend
matches. Show the whole JSON (plus any backend contention summary and suggestions)
and ask the user to confirm or change it. Write nothing before confirmation.

On confirmation, write the chosen path, creating its parent directory if needed.
If the write fails because of sandbox or permission restrictions (common for
`~/.agents/`), do not abort. Print the confirmed JSON and a ready-to-paste
command that saves it, with the chosen path, for example:

```bash
mkdir -p ~/.agents
cat > ~/.agents/dreamwork.json <<'EOF'
<confirmed JSON>
EOF
```

Then let the user choose how to continue:

- Save the file, after which the Architect verifies it is readable and parses to
  the confirmed JSON, and [resolution](#resolution) applies as normal.
- Authorise proceeding with the confirmed JSON for this run only, without saving it.
  Record in the plan that the config came from the wizard and was not saved, and
  snapshot it as `config.json` like any effective config.

Either way, planning continues.

## Migrating from version 4

Version 4 configs have no `backends` section. To migrate to `version: 5`: update
`version` to `5`, add `"backends": {}` if all targets are unconstrained cloud
endpoints, or declare named entries under `backends` for any swap-constrained or
single-slot hosts (verifying that no target matches multiple backends). Explain
the change and get explicit agreement before rewriting a config file. Runs already
in flight under a frozen `version: 4` proposal snapshot continue as unconstrained
without editing frozen proposal files.

## Migrating from version 3

Version 3 had single-target roles, a single reviewer for all review, `project.*`
paths and no council. To migrate to `version: 5`: wrap each role target in
`targets`, add `council`, add `backends` (`{}` when all targets are unconstrained),
move the local state path fact into the repository's `AGENTS.md` (or accept the
contract defaults), drop any other `project.*` path (including the legacy
`protocol_files` value, which has no current contract fact), and add the new
`workflow` keys. Explain the change and get explicit agreement before
rewriting a config file. Runs started under version 3 stay under the records they
started with; resuming one with this skill needs an explicit migration that
reconstructs counters and approval identity before dispatch.

## Migrating projects from tracked records or local trackers

The config schema does not change when a project moves from committed run records
or local flat-file issue tracking to local-state records and GitHub Issues: neither
fact ever belonged in config. Update the project's `AGENTS.md` instead, following
the [project contract](@/skills/planning/dreamwork/resources/manual/project-contract.md), and migrate any in-flight run as
[records](@/skills/planning/dreamwork/resources/manual/records.md#migrating-from-version-2-records) describes.

