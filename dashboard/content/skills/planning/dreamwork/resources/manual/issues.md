+++
title = "issues"
[extra]
skill = false
category = "planning"
mermaid = false
skill_name = "dreamwork"
+++

# Issues

## Tracker

GitHub Issues on the repository's GitHub remote is the only issue tracker. Dreamwork
keeps no issue state in local files: no local issue files, no local batch or
grouping lists and no per-issue review folders. Milestones replace epics (see the
[grouping model](#grouping-model)). Plans, receipts and other run records stay in
the git-ignored local state directory (see [records](@/skills/planning/dreamwork/resources/manual/records.md)); durable
summaries go to GitHub as issue comments and the pull request description.

### Entry preconditions

Check these before planning, and again on `resume`:

1. The initiating repository has a GitHub remote, and `gh repo view --json nameWithOwner`
   resolves it.
2. `gh auth status` shows an authenticated account with access to that repository.
3. The T3 Code issue tools are available: `read_issue`, `link_issue`,
   `comment_on_issue` and `set_issue_state`.

If any check fails, stop and report which one failed and the exact fix (add the
remote, run `gh auth login`, enable the tools). Never fall back to local files or
another tracker.

### Tooling split

T3 Code exposes no milestones, sub-issues, dependencies or label edits, so Dreamwork
pairs its issue tools with the `gh` CLI:

| Need | Tool |
| --- | --- |
| Read an issue's title, body, state and comments | T3 `read_issue` (or `gh issue view <number>`) |
| Link a run's issues to the Architect thread | T3 `link_issue` |
| Post the landing summary comment | T3 `comment_on_issue` |
| Close or reopen an issue | T3 `set_issue_state` |
| Create an issue with milestone, labels, parent and dependencies | `gh issue create --milestone --label --parent --blocked-by` |
| Edit milestone, labels, sub-issues and dependencies | `gh issue edit --milestone --add-label --remove-label --add-sub-issue --add-blocked-by` |
| Tick verified acceptance-criteria checkboxes in an issue body | `gh issue view <number> --json body` and `gh issue edit <number> --body-file <file>` |
| List and filter issues with metadata | `gh issue list --limit <n> --json number,title,state,labels,milestone,blockedBy,blocking,subIssues` |
| List milestones | `gh api --paginate "repos/{owner}/{repo}/milestones?state=all"` |
| Create, update or close a milestone | `gh api repos/{owner}/{repo}/milestones` |

Identify each issue as `#<number>`. Store `number`, `url` and `key` (for example
`issue-42`, used for local path components) for every issue in `run.json`.

## Grouping model

- **Milestones** are the delivery batch and the epic container. A milestone selection
  runs the milestone's open issues. List milestones with
  `gh api --paginate repos/{owner}/{repo}/milestones` and their issues with
  `gh issue list --milestone "<name>" --state open --limit <n>`.
- **Labels** select orthogonal slices (area, priority, size) and carry optional
  workflow tags. The project contract may name an `active_label` for issues in a
  running Dreamwork run and a `parked_label` for parked ones. Without them,
  Dreamwork writes no workflow labels.
- **Sub-issues** break a parent tracking issue into parts. When the human selects one
  parent `#N` whose `subIssues` list is not empty, propose its open sub-issues as the
  selection. Show nested sub-issues as a tree and ask before descending further. The
  parent stays a tracking issue and is not implemented unless the human says so.

## Selection

Resolve one of: explicit `#<number>` lists, a milestone, labels, a parent issue with
sub-issues, or a fresh prompt.

- Several labels mean their intersection
  (`gh issue list --label a --label b --limit <n>`) unless the human asks for a
  union.
- Enumerate completely before freezing a selection or its dependencies.
  `gh issue list` returns 30 results by default: pass `--limit` and confirm the
  result count is below it (or matches a total such as the milestone's
  `open_issues`), and read list APIs with `gh api --paginate`. A possibly truncated
  list blocks approval.
- Show the resolved list before approval. Summarise already-closed matches
  separately. An explicitly selected closed issue needs new scope, not automatic
  reimplementation.
- A fresh prompt produces draft issues in the local `plan.md`: title, body,
  acceptance criteria formatted as a Markdown task list (`- [ ] ...`) under an
  `## Acceptance criteria` heading, labels, milestone and `blockedBy`. A new
  milestone is drafted the same way. Nothing is created on GitHub before Gate 1.
- Flag issues too broad for one review cycle (many files, several security or
  recovery boundaries) and propose a split into draft sub-issues with staged
  acceptance.

Issue numbers, order and plans freeze at approval. Later label, milestone or
sub-issue edits on GitHub never expand a run. Adding or dropping issues mid-run is
Tier C ([autonomy](@/skills/planning/dreamwork/resources/manual/autonomy.md)): the affected issue parks while independent issues
continue.

## Dependencies

Native GitHub dependencies are the primary representation:

- Read them with `gh issue view <number> --json blockedBy,blocking` or in bulk with
  `gh issue list --json number,state,blockedBy,blocking`.
- Write them only after Gate 1: `gh issue create --blocked-by <numbers>` for new
  issues and `gh issue edit <number> --add-blocked-by <numbers>` for existing ones.

Also scan each selected issue's body for informal links such as `Blocked by #N` or
`Depends on #N`. Surface every match during planning and ask the human to confirm
it. A confirmed link goes into the plan and is written as a native dependency at
Gate 1; an unconfirmed one is ignored. Never infer a dependency silently.

Order by the dependency graph, not by issue number. Propose open prerequisites
outside the selection and show the expansion. Missing issues, cycles, dependencies
on another repository and closed prerequisites whose delivery cannot be verified
block approval. For audits these are findings to report, not prerequisites to fix.

## Per-issue mapping

Record for each issue in the plan: `#<number>`, URL, `key`, title, state, milestone,
labels, `blockedBy`, the acceptance criteria and where they come from (issue body or
drafted in the plan), and the planned GitHub writes. Children receive the issue
identifier, URL, title and acceptance criteria in their briefs.

## Lifecycle

The Architect performs every GitHub write. Children are read-only on GitHub: they
never create, edit, label, comment on, close or link issues or milestones.

### Before Gate 1

Zero GitHub writes. Read issues, milestones, labels and dependencies, and draft every
new issue, milestone, label change and dependency in the local `plan.md`.

### At Gate 1

Explicit approval grants scoped GitHub Issue and Milestone write authority for this
run, limited to what the plan lists:

- create the approved milestone and issues;
- set approved milestones, labels, parents and `blockedBy` links;
- apply `active_label` to the selected issues, if the contract names one;
- link each selected issue to the Architect thread with `link_issue`.

It grants no `git push`, pull request creation or release publication.

Every created issue body and milestone description ends with a stable marker,
`<!-- dreamwork:run=<run-id>:draft=<draft-id> -->`. Create items one at a time and
record each new milestone or issue number in `run.json` immediately, before
creating the next. On `resume` or after a failure, read `run.json`, then search
GitHub for the marker across all states (`gh issue list --state all` with `body`
in `--json`, and `gh api --paginate "repos/{owner}/{repo}/milestones?state=all"`,
both fully enumerated) before creating anything, so a retry never creates
duplicates. Exactly one match is adopted and recorded; more than one stops for the
human. Never match by title. If creation fails partway, stop, report what exists
and what is missing, and complete the rest on `resume`.

### During the run

Stay quiet on GitHub: no comments for dispatches, repair rounds, review verdicts or
council scores. Those stay in local records and reach GitHub only in the landing
summary and the pull request description.

Label writes for parking happen immediately when an issue parks: remove
`active_label` and, if the contract names one, apply `parked_label`. When a parked
issue resumes, reverse both. Issues marked `blocked_by_parked` keep their labels
unchanged while they wait. Record the park reason locally; it reaches the human in
the UAT packet.

### Issues that do not land

When the run ends with selected issues that did not land (UAT rejection, abandoned or
stopped runs, `blocked_by_parked` issues, or issues left out of a partial approval),
remove `active_label` from each of them. Issues the run parked keep `parked_label`;
no other issue gets it. Never delete, close or retitle issues or milestones to tidy
up; only the human decides that.

### At landing

Landing follows [UAT and landing](@/skills/planning/dreamwork/resources/manual/uat.md) after explicit UAT approval. For each landed
issue:

1. Remove `active_label`.
2. Resolve verified [acceptance-criteria checkboxes](#acceptance-criteria-checkboxes)
   in the issue body so no verified criterion stays unchecked.
3. Post one landing summary comment with `comment_on_issue` (template below).
4. Apply the closing policy from the project contract:
   - `pr_merge` (default): leave the issue open. The pull request body carries
     `Closes #<number>`, so GitHub closes it on merge.
   - `close_on_landing`: close it with `set_issue_state` after the comment and once
     no unresolved task-list checkboxes block closure. Use this only for projects
     that push directly without pull requests.

Close a milestone (`gh api -X PATCH repos/{owner}/{repo}/milestones/<number> -f state=closed`)
only when every issue in it is closed, or when the human asks.

Completion requires independent review acceptance, final council acceptance, run
verification, explicit UAT approval and landing on the captured branch.

### Acceptance-criteria checkboxes

Issues drafted by Dreamwork (and many pre-existing GitHub issues) express acceptance
criteria as Markdown task-list checkboxes (`- [ ]` or `* [ ]`). Some repository
rulesets and workflows refuse to close an issue, or block merging a pull request that
closes it, while unchecked task-list items remain.

Children stay read-only on GitHub: the Reviewer and final council verify every
criterion against the candidate and gates in their receipts, and only the Architect
edits the issue body on GitHub at landing (after UAT approval):

1. Read the live issue body (`gh issue view <number> --json body`). Skip this step
   when the body has no Markdown task-list checkboxes outside fenced code blocks.
2. Change `- [ ]` to `- [x]` (or `* [ ]` to `* [x]`, preserving indentation for
   nested items) only for acceptance-criteria items whose satisfaction is verified
   by the accepted Reviewer receipt, final council acceptance, run verification
   and Gate 2 UAT approval. Preserve every other line verbatim: prose,
   indentation, order, fenced code blocks, inline code and the trailing
   `<!-- dreamwork:run=... -->` marker.
3. Write the updated body through a temporary file outside the repository
   (`gh issue edit <number> --body-file <tmp>`), delete `<tmp>`, and re-read
   `gh issue view <number> --json body` to confirm the update took effect.
4. Check whether any unchecked task-list checkbox (`- [ ]` or `* [ ]`, at any
   indentation; `[x]` and `[X]` both count as checked) still remains outside
   fenced code blocks (for example, a human-added checklist item outside the
   verified acceptance criteria or an item deferred during UAT). Never silently
   tick an unverified box and never silently close over one: report the exact
   remaining unchecked line(s) to the human so they can resolve, remove, defer to
   a follow-up issue or explicitly waive them (recorded as a decision) before
   closure (under `close_on_landing`) or before merging the pull request (under
   `pr_merge`).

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

