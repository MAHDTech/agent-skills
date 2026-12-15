+++
title = "announcements-session-close-stabilized"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "acp"
+++

---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://agentclientprotocol.com/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://agentclientprotocol.com/llms.txt
> Use this file to discover all available pages before exploring further.

# Session Close is stabilized

> Announcement that the session/close method is now part of the stable ACP protocol.

**Published:** April 23, 2026

The [Session Close RFD](https://agentclientprotocol.com/rfds/session-close.md) has moved to Completed and the `session/close` method is stabilized.

When advertised via `sessionCapabilities.close`, Clients can now ask Agents to cancel any ongoing work for a session and free the resources associated with it, without having to terminate the whole ACP process. This lets long-running Clients keep memory, threads, and subprocesses under control as users accumulate sessions over time.

For the protocol documentation, see [Closing Active Sessions](https://agentclientprotocol.com/protocol/v1/session-setup.md#closing-active-sessions).


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
