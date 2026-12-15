+++
title = "announcements-message-id-stabilized"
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

# Message IDs are stabilized

> Announcement that optional Agent-generated message IDs are now part of the stable ACP v1 protocol.

**Published:** June 5, 2026

The [Message ID RFD](https://agentclientprotocol.com/rfds/message-id.md) has moved to Completed and optional Agent-generated `messageId` fields are stabilized in ACP v1.

Agents can attach opaque, unique IDs to streamed message chunks. Chunks with the same ID belong to the same message, while a changed ID marks a new message, giving Clients a reliable boundary beyond changes in chunk type.

For the protocol documentation, see [Message IDs](https://agentclientprotocol.com/protocol/v1/prompt-turn.md#message-ids).


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
