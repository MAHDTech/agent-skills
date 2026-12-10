+++
title = "overview-index"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "xai"
+++

#### Get started

# Get started with SpaceX Super Intelligence

Build with the Grok API: intelligent, fast, and cost-effective models across code, text, voice, image, and video.

* [Create API key](https://console.x.ai/team/default/api-keys)
* [Get started](/developers/quickstart)
* [Purchase credits](https://console.x.ai/team/default/billing)

```javascript
import { xai } from "@ai-sdk/xai";
import { generateText } from "ai";

const { text } = await generateText({
  model: xai("grok-4.7"),
  prompt: "Fix this function and explain the bug: function median(a){a.sort();return a[a.length/2]}",
});

console.log(text);
```

```python
from openai import OpenAI

client = OpenAI(
    api_key="<YOUR_XAI_API_KEY_HERE>",
    base_url="https://api.x.ai/v1",
)

response = client.responses.create(
    model="grok-4.7",
    input="Fix this function and explain the bug: function median(a){a.sort();return a[a.length/2]}",
)

print(response.output_text)
```

```bash
curl https://api.x.ai/v1/responses \
  -H "Authorization: Bearer $XAI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "model": "grok-4.7",
    "input": "Fix this function and explain the bug: function median(a){a.sort();return a[a.length/2]}"
  }'
```

```python
import os
from xai_sdk import Client
from xai_sdk.chat import user

client = Client(api_key=os.getenv("XAI_API_KEY"))

chat = client.chat.create(model="grok-4.7")
chat.append(user("Fix this function and explain the bug: function median(a){a.sort();return a[a.length/2]}"))

print(chat.sample().content)
```

## Models

We offer a range of models supporting multiple use cases and modalities.

* [Grok 4.7](/developers/models/grok-4.7): our flagship model for code and everything else: agentic tool calling, minimal hallucinations, configurable reasoning.
* [Voice API](/developers/model-capabilities/audio/voice): real-time conversations, speech-to-text, and text-to-speech.
* [Image & Video API](/developers/model-capabilities/imagine): turn ideas into reality with image and video generation.
* [All models](/developers/models)

### [Code API](/build)

Agentic coding with Grok Build (grok-4.7), our coding model, on the API and in Grok Build.

* Agentic coding workflows
* Powers Grok Build
* Available on the Grok API

### [Responses API](/developers/model-capabilities/text/generate-text)

Generate text, have conversations, use tools, and build AI-powered applications.

### [Voice API](/developers/model-capabilities/audio/text-to-speech)

Convert text to natural speech or transcribe audio with our voice models.

### [Image API](/developers/model-capabilities/images/generation)

Generate stunning images from text, edit existing images, and understand visual content.

### [Video API](/developers/model-capabilities/video/generation)

Bring an image to life, start from a simple text prompt, or even refine a complex cinematic sequence.

## Pricing

Live prices for the highlighted models; tools, batch, files and collections are on [API pricing](/developers/pricing).

### Text API Pricing

| Model | Context | Input / 1M tokens | Cached input / 1M tokens | Output / 1M tokens |
| --- | --- | --- | --- | --- |
| grok-4.7 (< 200k prompt tokens) | 500k | $2.00 | $0.50 | $6.00 |
| grok-4.7 (≥ 200k prompt tokens) | 500k | $4.00 | $1.00 | $12.00 |
| grok-4.6 (< 200k prompt tokens) | 500k | $2.00 | $0.50 | $6.00 |
| grok-4.6 (≥ 200k prompt tokens) | 500k | $4.00 | $1.00 | $12.00 |
| grok-4.5 (< 200k prompt tokens) | 500k | $2.00 | $0.30 | $6.00 |
| grok-4.5 (≥ 200k prompt tokens) | 500k | $4.00 | $0.60 | $12.00 |
| grok-4.3 (< 200k prompt tokens) | 1M | $1.25 | $0.20 | $2.50 |
| grok-4.3 (≥ 200k prompt tokens) | 1M | $2.50 | $0.40 | $5.00 |
| grok-4.20-multi-agent-0309 (< 200k prompt tokens) | 1M | $1.25 | $0.20 | $2.50 |
| grok-4.20-multi-agent-0309 (≥ 200k prompt tokens) | 1M | $2.50 | $0.40 | $5.00 |
| grok-4.20-0309-reasoning (< 200k prompt tokens) | 1M | $1.25 | $0.20 | $2.50 |
| grok-4.20-0309-reasoning (≥ 200k prompt tokens) | 1M | $2.50 | $0.40 | $5.00 |
| grok-4.20-0309-non-reasoning (< 200k prompt tokens) | 1M | $1.25 | $0.20 | $2.50 |
| grok-4.20-0309-non-reasoning (≥ 200k prompt tokens) | 1M | $2.50 | $0.40 | $5.00 |

*Prices shown per million tokens. Models listed with two rows use long context pricing: requests whose prompt reaches the listed token threshold are billed at the higher rate for all tokens in the request.*

### Image & Video Pricing

| Model | Cost |
| --- | --- |
| grok-imagine-image | $0.02 / image |
| grok-imagine-image-2.0 | $0.04 / image |
| grok-imagine-video | $0.050 / sec |
| grok-imagine-video-1.5 | $0.080 / sec |
| grok-imagine-video-1.5-lite | $0.020 / sec |

### Voice Pricing

| Mode | Cost |
| --- | --- |
| Speech to Speech (grok-voice-3.0) | $0.08 / min ($4.80 / hr)<br />$0.004 / text input |
| Speech to Speech (grok-voice-2.0) — Deprecated | $0.08 / min ($4.80 / hr)<br />$0.004 / text input |
| Speech to Text | $0.10 / hr (REST), $0.20 / hr (Streaming) |
| Text to Speech | $15.00 / 1M chars |

## Explore the Grok API documentation

* [Tools](/developers/tools/overview): search the web and execute code.
* [Files & Collections](/developers/files): upload files and chat with them.
* [Console](/console/usage): keys, usage, and billing.
* [API reference](/developers/rest-api-reference/inference)

In depth:

* [Quickstart](/developers/quickstart)
* [Models](/developers/models)
* [Pricing](/developers/pricing)
* [Function calling](/developers/tools/function-calling)
* [Web search](/developers/tools/web-search)
* [Structured outputs](/developers/model-capabilities/text/structured-outputs)
* [Batch API](/developers/advanced-api-usage/batch-api)
* [Community integrations](/developers/community)
* [Release notes](/developers/release-notes)
* [Grok Build overview](/build)
* [Grok Bot](/grok-bot/overview)


