+++
title = "announcements-tool-call-name-stabilized"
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

# Tool Call Names are stabilized

> Optional programmatic tool-call names are now part of the stable ACP protocol surfaces.

**Published:** September 17, 2026

The [Tool Call Name RFD](https://agentclientprotocol.com/rfds/tool-call-name.md) has moved to Completed,
stabilizing the optional `name` field on tool calls.

For protocol details, see [v1 Tool Calls](https://agentclientprotocol.com/protocol/v1/tool-calls.md) and
[v2 Tool Calls](https://agentclientprotocol.com/protocol/v2/tool-calls.md).


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
