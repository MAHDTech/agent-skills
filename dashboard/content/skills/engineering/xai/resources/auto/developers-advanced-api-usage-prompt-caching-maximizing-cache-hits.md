+++
title = "developers-advanced-api-usage-prompt-caching-maximizing-cache-hits"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "xai"
+++

#### Prompt caching

# Maximizing cache hits

## Set `prompt_cache_key`

The `prompt_cache_key` field in the request body routes requests with the same key to the same server. Since cache entries are stored per-server, this maximizes your cache hit rate.

```javascript customLanguage="javascriptXAI"
import { Grok } from '@grok/sdk';

const client = new Grok();

const response = await client.responses.create({
  model: 'grok-4.7',
  input: 'What is prompt caching?',
  prompt_cache_key: 'b79ad29b-b3f9-463c-bca6-041d5058d366',
});

console.log(response.toText());
console.log(
  `Cached tokens: ${response.usage.input_tokens_details.cached_tokens}`,
);
```

```javascript customLanguage="javascriptAISDK"
import { xai } from '@ai-sdk/xai';
import { generateText } from 'ai';

const { text, usage } = await generateText({
  model: xai('grok-4.7'),
  prompt: 'What is prompt caching?',
  providerOptions: {
    xai: {
      promptCacheKey: 'b79ad29b-b3f9-463c-bca6-041d5058d366',
    },
  },
});

console.log(text);
console.log(`Total tokens: ${usage.totalTokens}`);
```

```python customLanguage="pythonOpenAISDK"
from openai import OpenAI

client = OpenAI(
    api_key="YOUR_XAI_API_KEY",
    base_url="https://api.x.ai/v1",
)

response = client.responses.create(
    model="grok-4.7",
    input="What is prompt caching?",
    extra_body={
        "prompt_cache_key": "b79ad29b-b3f9-463c-bca6-041d5058d366",
    },
)

print(response.output_text)
print(f"Cached tokens: {response.usage.input_tokens_details.cached_tokens}")
```

```bash customLanguage="bash"
curl https://api.x.ai/v1/responses \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $XAI_API_KEY" \
  -d '{
    "model": "grok-4.7",
    "input": "What is prompt caching?",
    "prompt_cache_key": "b79ad29b-b3f9-463c-bca6-041d5058d366"
  }'
```

```javascript customLanguage="javascriptOpenAISDK"
import OpenAI from 'openai';

const client = new OpenAI({
  apiKey: 'YOUR_XAI_API_KEY',
  baseURL: 'https://api.x.ai/v1',
});

const response = await client.responses.create({
  model: 'grok-4.7',
  input: 'What is prompt caching?',
  prompt_cache_key: 'b79ad29b-b3f9-463c-bca6-041d5058d366',
});

console.log(response.output_text);
console.log(
  `Cached tokens: ${response.usage.input_tokens_details.cached_tokens}`,
);
```

## Set `x-grok-conv-id`

The `x-grok-conv-id` HTTP header functions identically to `prompt_cache_key`. Both the Responses API and the Chat Completions API accept either one; when a request sets both, `prompt_cache_key` takes priority. For example, on Chat Completions:

```bash customLanguage="bash"
curl https://api.x.ai/v1/chat/completions \
  -H "Content-Type: application/json" \
  -H "Authorization: Bearer $XAI_API_KEY" \
  -H "x-grok-conv-id: conv_abc123" \
  -d '{
    "model": "grok-4.7",
    "messages": [
      {"role": "system", "content": "You are Grok, a helpful and truthful AI assistant built by SpaceXSI."},
      {"role": "user", "content": "What is prompt caching?"}
    ]
  }'
```

## Set `x-grok-conv-id` metadata (gRPC API)

For the gRPC API using the xAI SDK, pass `x-grok-conv-id` as gRPC metadata to enable sticky routing for cache reuse.

```python customLanguage="pythonXAI"
from xai_sdk import Client
from xai_sdk.chat import system, user

client = Client(
    api_key="YOUR_API_KEY",
    metadata=(("x-grok-conv-id", "conv_abc123"),),
)

chat = client.chat.create(model="grok-4.7")
chat.append(system("You are Grok, a helpful and truthful AI assistant built by SpaceXSI."))
chat.append(user("What is prompt caching?"))

response = chat.sample()
print(f"Response: {response.content}")
print(f"Cached tokens: {response.usage.cached_prompt_text_tokens}")
```

## Next

* [What Breaks Caching](/developers/advanced-api-usage/prompt-caching/multi-turn)


