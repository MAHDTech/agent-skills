+++
title = "console-usage"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "xai"
+++

#### Key information

# Usage explorer

Sometimes as a team admin, you might want to monitor the API consumption, either to track spending, or to detect anomalies. Grok Console provides an easy-to-use [Usage Explorer](https://console.x.ai/team/default/usage?utm_source=docs\&utm_medium=referral\&utm_campaign=console-usage\&utm_content=usage) for team admins to track API usage across API keys, models, etc.

## Basic usage

[Usage Explorer](https://console.x.ai/team/default/usage?utm_source=docs\&utm_medium=referral\&utm_campaign=console-usage\&utm_content=usage) page provides intuitive dropdown menus for you to customize how you want to view the consumptions.

For example, you can view your daily credit consumption with `Granularity: Daily`:

\[Figure: Daily credit consumption in Grok Console Usage Explorer]

By default, the usage is calculated by cost in USD. You can select Dimension -> Tokens or Dimension -> Billing items to change the dimension to token count or billing item count.

\[Figure: Usage by token in Grok Console Usage Explorer]

You can also see the usage with grouping. This way, you can easily compare the consumption across groups. In this case, we are trying to compare consumptions across test and production API keys, so we select `Group by: API Key`:

\[Figure: Usage by API Key in Grok Console Usage Explorer]

## Filters

The basic usage should suffice if you are only viewing general information. However, you can also use filters to conditionally display information.

The filters dropdown gives you the options to filter by a particular API key, a model, a request IP, a cluster, or the token type.

\[Figure: Filters available in Usage Explorer]

## Get token counts and cost from the API

Usage Explorer queries the same backend as the Management API [usage endpoint](/developers/rest-api-reference/management/billing#daily-token-usage), so you can pull its numbers programmatically with a management key. Token counts correspond to the value `units`, and cost to `usd`. The token type corresponds to the field `unit_type`, the model to `description`, and the API key to `api_key_id`; use these field names in `groupBy` and `filters`.


