+++
title = "announcements-session-list-stabilized"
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

# Session List is stabilized

> Announcement that the session/list method is now part of the stable ACP protocol.

**Published:** March 9, 2026

The Session List RFD has moved to Completed and the session/list method is stabilized.

This gives clients a standard way to discover sessions known to an agent, making features like session history, session switching, and cleanup much easier to implement consistently across ACP clients.

For the shipped protocol, see [Session List](https://agentclientprotocol.com/protocol/v1/session-list.md). For the design history, see the [Session List RFD](https://agentclientprotocol.com/rfds/session-list.md).


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
