+++
title = "announcements-session-compaction-stabilized"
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

# Session compaction is stabilized

> Agents can report context compaction and the summary it retained in ACP v1 and the v2 baseline.

**Published:** October 9, 2026

The [Session Compaction RFD](https://agentclientprotocol.com/rfds/session-compaction.md) has moved to Completed. Agents can report context compaction with `compaction_update`, which carries a `compactionId` and a status of `in_progress`, `completed`, `failed`, or `cancelled`. Reporting progress is optional. A single update with `status: "completed"` is enough. An Agent can send the user-displayable summary that the compaction retained in the `summary` field, or stream it with `compaction_summary_chunk`. A compaction keeps its position in the session timeline and is part of replay. It does not tell the Client to discard earlier messages.

In [ACP v1](https://agentclientprotocol.com/protocol/v1/prompt-turn.md#session-compaction), Clients opt in with `clientCapabilities.session.compaction: {}`. In [ACP v2](https://agentclientprotocol.com/protocol/v2/prompt-lifecycle.md#session-compaction), no Client capability is needed.


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
