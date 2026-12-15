+++
title = "announcements-model-config-category-stabilized"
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

# Model Config Category is stabilized

> Announcement that the model_config session configuration category is now part of the stable ACP protocol.

**Published:** June 24, 2026

The [Model Config Option Category RFD](https://agentclientprotocol.com/rfds/model-config-category.md) has moved to Completed and the `model_config` category is stabilized.

Agents can use the category for model-related parameters such as context size or speed and quality trade-offs. Clients can then group those options near the primary model selector without depending on Agent-specific option IDs.

For the protocol documentation, see [Option Categories](https://agentclientprotocol.com/protocol/v1/session-config-options.md#option-categories).


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.
