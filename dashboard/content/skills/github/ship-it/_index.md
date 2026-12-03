+++
title = "ship-it"
description = "Commit pending changes, push the branch, open a Draft PR through CI before marking Ready, address review-bot findings, and notify the user when the user says \"ship it\". Trigger only on the phrase \"ship it\", not general commit or PR requests."
sort_by = "title"
template = "skill.html"
[extra]
skill = true
category = "github"
mermaid = false
+++


# Ship It

Fast-path shortcut triggered when the user says "ship it": verify branch and changes, commit pending work, push to `origin`, open a new PR as Draft first so CI passes before review bots (such as Copilot) scan it, promote to Ready, handle verified review-bot findings, and notify the user for review.

Only run this workflow when the user explicitly says "ship it" (or an unambiguous variant such as "ship it now"). For interactive draft review before opening a PR, use `/gh-create-pr`.

## 1. Detect the base branch and ensure a feature branch

Detect the repository's default branch, trying each method until one succeeds:

```bash
BASE_BRANCH=$(gh repo view --json defaultBranchRef -q '.defaultBranchRef.name' 2>/dev/null)
[ -n "$BASE_BRANCH" ] || BASE_BRANCH=$(git remote show origin 2>/dev/null | grep "HEAD branch" | cut -d: -f2 | xargs)
[ -n "$BASE_BRANCH" ] || BASE_BRANCH=$(git symbolic-ref refs/remotes/origin/HEAD 2>/dev/null | sed 's@^refs/remotes/origin/@@')
```

If every method fails, stop and ask the user which base branch to target. Fetch the base ref and capture `BASE_REF` (preferring `origin/$BASE_BRANCH`):

```bash
git fetch origin "$BASE_BRANCH" 2>/dev/null || true
BASE_REF=""
if git rev-parse --verify "origin/$BASE_BRANCH" >/dev/null 2>&1; then
  BASE_REF="origin/$BASE_BRANCH"
elif git rev-parse --verify "$BASE_BRANCH" >/dev/null 2>&1; then
  BASE_REF="$BASE_BRANCH"
fi
```

If `BASE_REF` is still empty (neither `origin/$BASE_BRANCH` nor `$BASE_BRANCH` exists locally), stop and ask the user for a valid base branch or ref before continuing.

Check the current branch with `git branch --show-current`:

- If on `BASE_BRANCH` or detached `HEAD`, create a descriptive feature branch before committing (for example `git checkout -b feat/<short-slug>` or `fix/<short-slug>`). Never commit or push directly to the default branch.
- If already on a non-default feature branch, stay on it.

## 2. Inspect changes and run secret preflight

Check working tree state and commits ahead of `BASE_REF`:

```bash
git status --short
git log "$BASE_REF"..HEAD --oneline
```

- If there are no staged/unstaged changes and zero commits ahead of `BASE_REF`, report that there is nothing to ship and stop.
- Stage only the intended files for the current work by explicit path. Exclude sensitive or temporary files (`.env`, private keys, tokens, credentials, swap files). If unrelated or suspicious untracked files are present, stop and ask the user before staging them.
- Before committing, scan staged changes and the planned commit message for secrets, credentials, internal URLs, or private paths (follow `/gh-pr-comments` for the full checklist when installed). If any secret or sensitive detail is found, stop before committing and report it to the user.

## 3. Commit pending changes

If there are staged or pending changes to commit:

1. Write a Conventional Commit subject (`type(scope): description`, lowercase type, 70 characters or fewer, no trailing period, no em-dashes).
2. Commit with repository hooks enabled (never pass `--no-verify`). If a pre-commit hook reformats files or reports an issue, fix the issue, re-stage, and commit cleanly:

   ```bash
   git add <specific intended files>
   git commit -m "<conventional commit subject>"
   ```

If the working tree is already clean and the branch has commits ahead of `BASE_REF`, skip committing and proceed to step 4.

## 4. Push and open a Draft PR (or update an existing PR)

1. Scan every outgoing commit's diff (including merge-commit diffs via `-m`), earlier commits on the branch, and commit messages (including any hook-modified commit from step 3) for secrets, credentials, internal URLs, or private paths before pushing:

   ```bash
   git log -p -m "$BASE_REF"..HEAD
   ```

   If any outgoing commit contains a secret or sensitive detail (even if a later commit removes it), stop before pushing and report it to the user.

2. Push the branch and set upstream tracking (running inside the repository's required shell environment if `pre-push` hooks depend on it; never pass `--no-verify`):

   ```bash
   git push -u origin HEAD
   ```

3. Check for an existing open PR on the current branch, including whether it is currently a Draft, so you summarize against its actual base branch when updating an existing PR (for example a release or stacked branch):

   ```bash
   gh pr view --json number,url,state,baseRefName,isDraft 2>/dev/null
   ```

   If an existing PR is returned with `state == "OPEN"` and its `baseRefName` differs from `BASE_BRANCH`, fetch `origin "$baseRefName"` and set `BASE_BRANCH` and `BASE_REF` to that PR's base branch (stopping to ask the user if neither `origin/$BASE_BRANCH` nor `$BASE_BRANCH` exists locally).

4. Draft the PR title (Conventional Commit format, 70 characters or fewer) and concise PR body from `git diff "$BASE_REF"...HEAD --stat` and `git log "$BASE_REF"..HEAD --oneline`. Follow [pr-format.md](@/skills/github/gh-create-pr/resources/manual/pr-format.md) when installed; otherwise include a one-sentence summary, bulleted key changes, and verification results. Omit comment attribution callouts and `Created with <model>` footers.

5. Write the body to a temporary file outside the repository so it never dirties the working tree, then scan the final PR title and `$PR_BODY` contents for secrets, credentials, internal URLs, or private paths (follow `/gh-pr-comments` for the full checklist when installed):

   ```bash
   PR_BODY="$(mktemp -d)/PR_DESCRIPTION.md"
   ```

   If anything sensitive is present, redact it or stop and ask the user before publishing.

6. Create a new **Draft** PR or update the existing open PR targeting `BASE_BRANCH`:

   ```bash
   # If step 3 found a PR with state == "OPEN":
   gh pr edit <number> --title "<title>" --body-file "$PR_BODY"

   # If no PR exists, or the returned PR is CLOSED or MERGED (open as Draft first):
   gh pr create --draft --base "$BASE_BRANCH" --title "<title>" --body-file "$PR_BODY"
   ```

   - When T3 Code PR tools are available, prefer `pull_request_create` (with `draft: true`) and `link_pull_request` (or `pull_request_read` for inspecting state).
   - If GitHub rejects `--draft` because the repository plan does not support Draft pull requests, open it Ready instead and note that fallback.
   - If an existing open PR is already **Ready** (`isDraft == false`), leave it Ready (do not demote back to Draft) and skip straight to step 6.
   - If `gh pr create` or `gh pr edit` fails due to a GraphQL rate limit, fall back to the REST API (`gh api "repos/{owner}/{repo}/pulls" ...`).

7. Delete the temporary directory with `rm -rf "$(dirname "$PR_BODY")"`.

## 5. Gate Draft CI and promote to Ready

Run this step whenever the PR is currently a Draft (newly created Draft PR, or an existing open Draft PR):

1. **Check whether Draft CI will run.** Capture `HEAD_SHA=$(git rev-parse HEAD)`. Do not treat an empty check list immediately after creation or push as proof that no checks exist: GitHub may still be scheduling them. Inspect `.github/workflows/` (and `gh run list --commit "$HEAD_SHA" --json name,status,conclusion`) to see whether any workflow triggers on Draft pull requests.
   - If workflow triggers confirm no CI runs on a Draft PR, skip waiting and promote immediately in item 4 below.
2. **Wait for Draft CI to complete.**
   - In T3 Code, use `watch_pull_request` and end the turn to wait reactively (never poll or sleep).
   - Outside T3 Code (CLI harnesses without `watch_pull_request`), run `gh pr checks <number> --watch`.
3. **Handle Draft CI failures (bounded: max 2 repair attempts + 1 flake rerun).** When checks finish with any failure, inspect the failing logs (`ci_logs` in T3 Code, or `gh run view <run-id> --log-failed`):
   - **Infrastructure flake** (runner loss, outage, rate limit, transient network error): rerun failed jobs once (`ci_rerun`, or `gh run rerun <run-id> --failed`) without pushing, then wait again.
   - **Clear CI defect** (lint, format, type check, build, or deterministic test failure): fix locally, run the relevant local checks, secret-scan the diff, commit cleanly with repository hooks enabled (never `--no-verify`), push while **staying in Draft**, and return to item 2 above.
   - **Stop in Draft** if the fix is ambiguous or out-of-scope, or if the 2-attempt repair cap (or 1 flake rerun) is exhausted: leave the PR as Draft so review bots do not burn tokens on a red build, unwatch if watching, and report the failure summary and PR URL to the user.
4. **Promote to Ready.** Once every expected Draft CI check on `HEAD_SHA` passes, mark the PR ready for review:

   ```bash
   gh pr ready <number>
   ```

   (In T3 Code, use `pull_request_update` with `ready: true` when available.)

## 6. Wait for Ready-stage CI and review bots (e.g. Copilot)

After promoting to Ready (or after updating an already-Ready PR in step 4):

1. **Wait for ready-stage checks and review bots to settle** on `HEAD_SHA`:
   - In T3 Code, use `watch_pull_request` until ready-stage checks (`ready_for_review` / `synchronize` workflows) and active or expected review bots (such as Copilot) complete on `HEAD_SHA`.
   - Outside T3 Code, wait for checks (`gh pr checks <number> --watch` if any checks are running) and check reviews (`gh api --paginate "repos/{owner}/{repo}/pulls/<number>/reviews"` matching `commit_id == HEAD_SHA`) and check runs (`gh api "repos/{owner}/{repo}/commits/$HEAD_SHA/check-runs"`). Do not wait indefinitely if no review bot is configured or active on the repository; if a bot check stays stuck or never triggers after checks finish, report that clearly to the user.
2. **Inspect unresolved review threads** (`pull_request_read` with `include: ["threads"]`, or `gh api graphql` querying `reviewThreads`):
   - **Human reviewer threads:** never reply to, resolve, or dismiss human threads without explicit user direction. Summarize them for the user in step 7.
   - **Review-bot threads (Copilot and other bots):** verify each claim against the source at `HEAD_SHA`:
     - **Decline false positives or out-of-scope suggestions:** reply with concise evidence (file, line, and why existing code handles it or why it is out of scope) and resolve the thread. Never push for a decline, and never resolve a thread without replying.
     - **Fix verified issues (max 2 Ready-stage repair passes):** batch all verified bot findings and any ready-stage CI failures into one fix pass (no multi-agent council needed). Run local checks and hooks, secret-scan, commit cleanly, and push once **while staying Ready** (do not demote back to Draft). Reply to each fixed bot thread with the fixing commit SHA and what changed, resolve those threads, and return to item 1 above to verify CI and bots settle on the new head.
     - If a finding is ambiguous, requires product judgment, or exceeds the 2-pass cap, stop without pushing further and report the remaining threads to the user.

## 7. Notify the user for review

Never merge the PR, enable auto-merge, or bypass branch protection.

Once Ready-stage CI is green and review-bot threads are settled (or if stopped early due to ambiguity or exhausted retries):

1. Stop any active T3 PR watch (`unwatch_pull_request`).
2. Report concisely to the user:
   - branch name and final commit SHA;
   - PR URL and state (`Ready` for review, or `Draft` if stopped on Draft CI);
   - CI check summary and review-bot summary (fixed threads with commit SHA, declined threads with reason, and any open or human threads needing attention).

## Completion criteria

- Pending work is committed cleanly on a non-default branch with hooks passing.
- New PRs open as Draft and clear Draft CI before being marked Ready (existing Ready PRs stay Ready on updates).
- Ready-stage CI and review-bot threads are checked, verified bot issues are fixed in batched passes (max 2) with replies, false positives are declined with evidence, and human threads are left untouched.
- Temporary PR body files are removed, any PR watch is cleared, and the branch name, final commit SHA, CI/bot summary, and PR URL are reported to the user for review.

