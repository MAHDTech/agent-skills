+++
title = "announcements-session-resume-stabilized"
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

# Session Resume is stabilized

> Announcement that the session/resume method is now part of the stable ACP protocol.

**Published:** April 22, 2026

The Session Resume RFD has moved to Completed and the `session/resume` method is stabilized.

Unlike `session/load`, `session/resume` reconnects clients to an existing session without replaying the conversation history. This is a simpler primitive for agents that can restore context but don't implement full history replay, and it gives proxies and adapters a foundation they can build `session/load` semantics on top of.

For the shipped protocol, see [Resuming Sessions](https://agentclientprotocol.com/protocol/v1/session-setup.md#resuming-sessions). For the design history, see the [Session Resume RFD](https://agentclientprotocol.com/rfds/session-resume.md).


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
