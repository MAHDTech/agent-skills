+++
title = "x-subscription-sign-in-domains"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "xai"
+++

#### Sign-in

# Which domains does Grok Build sign-in need?

Grok Build sign-in has moved to `accounts.spacexsi.com`, which replaces `authenticator.cursor.sh` as the sign-in page. `accounts.x.ai` also serves it during the transition. Your Grok Build app, site, and SSO tiles keep working, and existing sessions stay signed in.

If your company uses a firewall or proxy allowlist (for example, Zscaler), add the domains below. If `accounts.spacexsi.com` is blocked on your network, sign-in falls back to `authenticator.cursor.sh` for now, so nobody is locked out. The fallback retires on November 30, 2026. After that, sign-in requires `accounts.spacexsi.com`.

If your team has bookmarks or internal docs that point to `authenticator.cursor.sh`, update them to `accounts.spacexsi.com`.

## Prefer wildcards

Use wildcards when you can, so you do not have to update the list later:

* `*.spacexsi.com` (covers `accounts.spacexsi.com` and related auth hosts)
* `*.grok.com` (covers `auth.grok.com` and `grok.com`)
* `*.grokusercontent.com` (covers `auth.grokusercontent.com`; serves user-generated Grok content)
* `*.grokipedia.com` (covers `auth.grokipedia.com`; Grokipedia shares Grok accounts)

## Minimum hosts

If your policy will not allow wildcards, allow at least:

* `accounts.spacexsi.com`
* `accounts.x.ai` (during the transition)
* `auth.grok.com`
* `auth.grokusercontent.com`
* `auth.grokipedia.com`
* `grok.com`

## Still required for Grok Build itself

These are unchanged:

* `*.cursor.sh`, which covers `authenticator.cursor.sh`
* `*.cursor-cdn.com`
* `*.cursorapi.com`
* `*.cursorvm.com` and `*.*.cursorvm.com`

## Notes for IT admins

* Existing sessions stay signed in. This is not a forced logout.
* SSO IdP configuration, including Okta tiles and ACS URLs, does not need to change.
* The Grok Build app, website, and API hosts (`cursor.com`, `api*.cursor.com`) are not changing.

If login fails and your network uses an allowlist, have IT add the domains above, then retry from `accounts.spacexsi.com` or your existing IdP.

For every host the app needs, see [Network configuration](/build/agents-window/enterprise/network-configuration).


