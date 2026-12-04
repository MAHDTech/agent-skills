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

1. Check for an existing open PR for this branch from the `origin` push repository before pushing, including its draft and auto-merge state, so you catch auto-merge early, avoid matching a same-named branch from an unrelated fork, and summarize against the PR's actual base branch (for example a release or stacked branch):

   ```bash
   CURRENT_BRANCH="$(git branch --show-current)" || exit 1
   ORIGIN_PUSH_URL="$(git remote get-url --push origin)" || exit 1
   ORIGIN_REPO="$(gh repo view "$ORIGIN_PUSH_URL" --json nameWithOwner -q '.nameWithOwner')" || exit 1
   [ -n "$CURRENT_BRANCH" ] && [ -n "$ORIGIN_REPO" ] || exit 1
   PR_LIST_JSON="$(gh pr list --head "$CURRENT_BRANCH" --state open --limit 100 \
     --json number,url,state,baseRefName,isDraft,autoMergeRequest,headRepository,headRepositoryOwner)" || exit 1
   PR_COUNT="$(printf '%s\n' "$PR_LIST_JSON" | jq 'length')" || exit 1
   [ "$PR_COUNT" -lt 100 ] || { echo "PR list reached limit 100; paginate before continuing" >&2; exit 1; }
   printf '%s\n' "$PR_LIST_JSON" | jq --arg repo "$ORIGIN_REPO" \
     '[.[] | select(((.headRepositoryOwner.login + "/" + .headRepository.name) | ascii_downcase) == ($repo | ascii_downcase))]'
   ```

   (`gh pr list --head` takes a bare branch name and does not accept `owner:branch`, so always filter by the returned head repository owner and name against `git remote get-url --push origin`.) When T3 Code PR tools are available, use `pull_request_list` or `pull_request_read` (checking `truncated == false` or paginating `nextCursor` completely) and match against `ORIGIN_REPO` and `CURRENT_BRANCH`. Verify every lookup command exits `0`, confirm `ORIGIN_REPO` is non-empty, and reject a full 100-result page (`PR_COUNT >= 100`, or `truncated == true`) as potentially truncated before treating an empty filtered list (`[]`) as authoritative proof that no open PR exists; stop and report any lookup or truncation error rather than pushing past the state check. If multiple open PRs match, stop and ask the user which PR to update rather than editing an ambiguous PR.
   - If the uniquely matched open PR has auto-merge enabled (`autoMergeRequest` is non-null, or `autoMergeEnabled: true` in T3 `pull_request_read`), stop before pushing and ask the user whether to disable auto-merge (`gh pr merge <number> --disable-auto`) before pushing, so GitHub cannot merge the branch before bot review or user handoff.
   - If the uniquely matched open PR has `state == "OPEN"` and its `baseRefName` differs from `BASE_BRANCH`, fetch `origin "$baseRefName"` and set `BASE_BRANCH` and `BASE_REF` to that PR's base branch (stopping to ask the user if neither `origin/$BASE_BRANCH` nor `$BASE_BRANCH` exists locally).

2. Scan every outgoing commit's diff (including merge-commit diffs via `-m`), earlier commits on the branch, and commit messages (including any hook-modified commit from step 3) for secrets, credentials, internal URLs, or private paths before pushing:

   ```bash
   git log -p -m "$BASE_REF"..HEAD
   ```

   If any outgoing commit contains a secret or sensitive detail (even if a later commit removes it), stop before pushing and report it to the user. Repeat this exact outgoing-commit scan after hooks and before every later repair push in steps 5 and 6.

3. Push the branch and set upstream tracking (running inside the repository's required shell environment if `pre-push` hooks depend on it; never pass `--no-verify`):

   ```bash
   git push -u origin HEAD
   ```

4. Draft the PR title (Conventional Commit format, 70 characters or fewer) and concise PR body from `git diff "$BASE_REF"...HEAD --stat` and `git log "$BASE_REF"..HEAD --oneline`. Follow [pr-format.md](@/skills/github/gh-create-pr/resources/manual/pr-format.md) when installed; otherwise include a one-sentence summary, bulleted key changes, and verification results. Omit comment attribution callouts and `Created with <model>` footers.

5. Write the body to a temporary file outside the repository so it never dirties the working tree, then scan the final PR title and `$PR_BODY` contents for secrets, credentials, internal URLs, or private paths (follow `/gh-pr-comments` for the full checklist when installed):

   ```bash
   PR_BODY="$(mktemp -d)/PR_DESCRIPTION.md"
   ```

   If anything sensitive is present, redact it or stop and ask the user before publishing.

6. Create a new **Draft** PR or update the existing open PR targeting `BASE_BRANCH`:

   ```bash
   # If step 4 item 1 found a PR with state == "OPEN":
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

1. **Refresh `HEAD_SHA` and check whether Draft CI will run.** Capture `HEAD_SHA=$(git rev-parse HEAD)` and confirm it matches the PR's `headRefOid`. Do not treat an empty check list immediately after creation or push as proof that no checks exist: GitHub or external CI apps may still be scheduling them. Inspect all of:
   - GitHub Actions workflow triggers in `.github/workflows/` and `gh run list --commit "$HEAD_SHA" --json name,status,conclusion`;
   - external check runs and commit statuses (`gh pr view <number> --json statusCheckRollup`, `gh api "repos/{owner}/{repo}/commits/$HEAD_SHA/check-runs"`, and `gh api "repos/{owner}/{repo}/commits/$HEAD_SHA/status"`), plus any configured required status checks on `BASE_BRANCH`.
   - Only when neither GitHub Actions triggers nor external/required CI checks run on a Draft PR, skip waiting and promote immediately in item 4 below.
2. **Wait for Draft CI to complete.**
   - In T3 Code, use `watch_pull_request` and end the turn to wait reactively (never poll or sleep).
   - Outside T3 Code (CLI harnesses without `watch_pull_request`), run a bounded wait such as `timeout 15m gh pr checks <number> --watch` (checking `gh pr view <number> --json statusCheckRollup` on timeout so a hung check does not block forever; report stalled checks to the user while staying in Draft).
3. **Handle Draft CI failures (bounded: max 2 repair attempts + 1 flake rerun).** When checks finish with any failure, inspect the failing logs (`ci_logs` in T3 Code, or `gh run view <run-id> --log-failed`):
   - **Infrastructure flake** (runner loss, outage, rate limit, transient network error): rerun failed jobs once (`ci_rerun`, or `gh run rerun <run-id> --failed`) without pushing, then wait again.
   - **Clear CI defect** (lint, format, type check, build, or deterministic test failure): fix locally, run the relevant local checks, commit cleanly with repository hooks enabled (never `--no-verify`), repeat step 4 item 2's outgoing-commit secret scan after hooks, verify auto-merge is not enabled, push while **staying in Draft**, and return to item 1 above to refresh `HEAD_SHA` and expected Draft checks.
   - **Stop in Draft** if the fix is ambiguous or out-of-scope, or if the 2-attempt repair cap (or 1 flake rerun) is exhausted: leave the PR as Draft so review bots do not burn tokens on a red build, unwatch if watching, and report the failure summary and PR URL to the user.
4. **Promote to Ready.** Once every expected Draft CI check on `HEAD_SHA` passes, re-read the PR's live `headRefOid` immediately before promotion and confirm it still equals `HEAD_SHA`. If another commit was pushed while Draft CI ran, stop without promoting, unwatch if watching, and notify the user. Otherwise mark the PR ready for review:

   ```bash
   gh pr ready <number>
   ```

   (In T3 Code, use `pull_request_update` with `ready: true` when available.)

## 6. Wait for Ready-stage CI and review bots (e.g. Copilot)

Run this step on every Ready PR entry (after Draft promotion, after updating an existing Ready PR, after the unsupported-Draft fallback, or after a Ready-stage repair push):

1. **Refresh `HEAD_SHA`, track expected Ready checks, and wait for bots to settle:**
   - Capture `HEAD_SHA=$(git rev-parse HEAD)` and verify it matches the PR's current `headRefOid` before matching reviews or reading check runs.
   - Determine every expected Ready-stage check for the event that produced `HEAD_SHA` (`ready_for_review` after promotion, `synchronize` after a push): workflows triggering on that event, required checks and external check suites, any job skipped while Draft, and any expected check carried forward from a prior Ready head (including non-required `ready_for_review`-only workflows that failed on the previous head). Do not count a required or expected job skipped as a Draft as passing; if no supported trigger can run an expected or carried-forward check on `HEAD_SHA`, stop and report it to the user.
   - Establish whether any active or configured review bot (such as Copilot) triggers automatically on new pushes (Copilot's review-on-new-pushes setting is optional). On existing-PR updates and Ready-stage repair pushes, if a bot reviewed an earlier head or is configured but will not auto-trigger on `synchronize`, request or re-request its review (`gh api -X POST "repos/{owner}/{repo}/pulls/<number>/requested_reviewers" -f 'reviewers[]=<bot-login>'`) rather than waiting for a missing review.
   - In T3 Code, use `watch_pull_request` until every expected check has appeared and completed on `HEAD_SHA` and every active or requested review bot has submitted a review on `HEAD_SHA`. On each wake (and on resume), apply missing-review and stalled-review exits so a broken bot never blocks CI repair or handoff indefinitely:
     - **Missing review:** once every other expected check on `HEAD_SHA` has completed and no check run or pending review request for the bot is active, re-read the PR reviews; if the bot still has no review on `HEAD_SHA`, unwatch and notify the user.
     - **Stalled review:** once every other check on `HEAD_SHA` has completed (passed or failed), a bot review is stalled if either (a) the bot's check run has stayed `in_progress` with no update for more than 15 minutes, or (b) a pending review request for that bot has produced neither a check run nor a submitted review on `HEAD_SHA` for more than 15 minutes since the push, promotion, or review request. Unwatch and notify the user. If a wake leaves only the bot check or pending review request inside that 15-minute window, tell the user when it will count as stalled because a hung check or silent request may never wake the thread again.
   - Outside T3 Code, bound any CLI wait (for example `timeout 15m gh pr checks <number> --watch`) rather than running an unbounded watch, then inspect reviews (`gh api --paginate "repos/{owner}/{repo}/pulls/<number>/reviews"` matching `commit_id == HEAD_SHA`), pending review requests (`gh api "repos/{owner}/{repo}/pulls/<number>/requested_reviewers"`), and check runs (`gh api "repos/{owner}/{repo}/commits/$HEAD_SHA/check-runs"`). Do not wait indefinitely if no review bot is configured or active on the repository; apply the same missing-review and 15-minute stalled-review exits (covering both hung bot checks and silent pending review requests) before handing off to the user.
2. **Triage Ready-stage CI failures independently (shared bounded cap: max 2 Ready-stage repair passes + 1 flake rerun):**
   - Inspect any failing Ready-stage check (`ci_logs` or `gh run view <run-id> --log-failed`) even when there are zero review-bot threads.
   - Rerun clear infrastructure flakes once without pushing (unless a verified repair push will trigger the same check on the new head anyway).
   - Add every real Ready-stage CI defect to the batched Ready-stage repair pass below, carrying each failing check forward as expected on the next head (or stop and report if ambiguous, out-of-scope, or retries are exhausted).
3. **Inspect unresolved review threads** (`pull_request_read` with `include: ["threads"]`, or `gh api graphql` querying `reviewThreads`):
   - **Human reviewer threads:** never reply to, resolve, or dismiss human threads without explicit user direction. Summarize them for the user in step 7.
   - **Review-bot threads (Copilot and other bots):** verify each claim against the source at `HEAD_SHA`:
     - **Decline false positives or out-of-scope suggestions:** format the reply with `/gh-pr-comments` (account-aware attribution callout and outgoing-payload secret/private-path scan), post concise evidence (file, line, and why existing code handles it or why it is out of scope), and resolve the thread. Never push for a decline, and never resolve a thread without replying.
     - **Collect verified bot fixes** for the single batched repair pass below.
4. **Run one batched Ready-stage repair pass (when any verified CI failure or bot finding needs a fix, max 2 passes):**
   - If any finding is ambiguous, requires product judgment, or exceeds the 2-pass cap, stop without pushing further and report the remaining failures or threads to the user.
   - Before pushing a Ready-stage repair, verify that every carried-forward expected check (including any failing `ready_for_review`-only workflow) has a supported trigger that will run on the new head (`synchronize`); if not, stop before pushing and notify the user.
   - Otherwise fix all verified CI failures and bot findings together in one pass (no multi-agent council needed). Run local checks and commit cleanly with repository hooks enabled (never `--no-verify`).
   - Repeat step 4 item 2's outgoing-commit secret scan after hooks, and verify auto-merge is not enabled on the PR (`autoMergeRequest` / `autoMergeEnabled`; if auto-merge is enabled, stop and ask the user or disable it only with explicit authorization before pushing).
   - Push once **while staying Ready** (do not demote back to Draft). For each fixed bot thread, format the reply with `/gh-pr-comments` (account-aware attribution and outgoing-payload secret scan), reply with the fixing commit SHA and what changed, resolve those threads, and return to item 1 above to refresh `HEAD_SHA` and verify Ready checks and bots settle on the new head.

## 7. Notify the user for review

Never merge the PR, enable auto-merge, or bypass branch protection.

Once Ready-stage CI is green and review-bot threads are settled (or if stopped early due to ambiguity, auto-merge, missing triggers, or exhausted retries):

1. Stop any active T3 PR watch (`unwatch_pull_request`).
2. Report concisely to the user:
   - branch name and final commit SHA;
   - PR URL and state (`Ready` for review, or `Draft` if stopped on Draft CI);
   - CI check summary and review-bot summary (fixed threads with commit SHA, declined threads with reason, and any open or human threads needing attention).

## Completion criteria

- Pending work is committed cleanly on a non-default branch with hooks passing, and outgoing commits are secret-scanned before every push.
- Auto-merge is checked before pushing to an existing PR so a push never merges ahead of review or handoff.
- New PRs open as Draft and clear Draft CI (Actions and external checks) before being marked Ready (existing Ready PRs stay Ready on updates).
- Ready-stage CI and review-bot threads are checked on the verified `HEAD_SHA`, verified CI/bot issues are fixed in batched passes (max 2) with replies, false positives are declined with evidence, and human threads are left untouched.
- Temporary PR body files are removed, any PR watch is cleared, and the branch name, final commit SHA, CI/bot summary, and PR URL are reported to the user for review.

