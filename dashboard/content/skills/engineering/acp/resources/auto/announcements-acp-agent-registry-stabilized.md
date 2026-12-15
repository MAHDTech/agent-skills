+++
title = "announcements-acp-agent-registry-stabilized"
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

# ACP Registry is stabilized

> Announcement that the ACP Registry RFD has been completed and the registry is stabilized.

**Published:** March 9, 2026

The ACP Registry RFD has moved to Completed and the initial version of the registry is stabilized.

The registry gives ACP clients a standard way to discover, install, and configure compatible agents. It introduces a curated catalog and a shared manifest format so editors and other clients do not need to invent their own integration metadata.

If you want to explore the shipped experience, start with [ACP Registry](https://agentclientprotocol.com/get-started/registry.md). For the design history and rationale, see the [ACP Agent Registry RFD](https://agentclientprotocol.com/rfds/acp-agent-registry.md).


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
