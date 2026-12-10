+++
title = "a2a"
description = "Build, integrate, or debug Agent2Agent (A2A) protocol agents and clients against the v1.0 spec. Use for Agent Cards, tasks, streaming, push notifications, protocol bindings, or SDKs."
sort_by = "title"
template = "skill.html"
[extra]
skill = true
category = "engineering"
mermaid = true
+++


# Agent2Agent (A2A) Protocol

Target **A2A Protocol v1.0** (`lf.a2a.v1`). The Protocol Buffer definition `specification/a2a.proto` is the single normative source of truth for all operations, wire fields, and enum names; the JSON Schema is a non-normative build artifact.

The vendored documentation bundle `resources/auto/llms-full.txt` is the local source of truth. Verify method names, field names, enum values, and error mappings against it before writing code, because pre-v1.0 A2A knowledge (v0.3 `message/send` methods, `kind` discriminators, lowercase states and roles, top-level `AgentCard.url`, `/v1/` REST paths, and RFC 9457 HTTP errors) is invalid in v1.0.

## Lookup protocol

Search `resources/auto/llms-full.txt` by `<file path="...">` marker to jump directly to the authoritative section:

| Topic                                                                    | Marker in `resources/auto/llms-full.txt`                                             |
| ------------------------------------------------------------------------ | ------------------------------------------------------------------------------------ |
| Normative service RPCs, messages, enums, and `REQUIRED` annotations      | `<file path="specification/a2a.proto">`                                              |
| Full v1.0 specification (operations, bindings, headers, errors, signing) | `<file path="docs/specification.md">`                                                |
| Breaking changes and migration from v0.3.0 to v1.0                       | `<file path="docs/whats-new-v1.md">`                                                 |
| Core concepts, task lifecycle, and multi-turn patterns                   | `<file path="docs/topics/key-concepts.md">`, `docs/topics/life-of-a-task.md`         |
| Agent Card discovery, caching, and security                              | `<file path="docs/topics/agent-discovery.md">`                                       |
| SSE streaming and webhook push notifications                             | `<file path="docs/topics/streaming-and-async.md">`                                   |
| Enterprise security, tracing, and multi-tenancy                          | `<file path="docs/topics/enterprise-ready.md">`, `docs/topics/multi-tenancy.md`      |
| Extensions, custom bindings, and governance                              | `<file path="docs/topics/extensions.md">`, `docs/topics/custom-protocol-bindings.md` |
| Official SDKs and Python API reference                                   | `<file path="docs/sdk/index.md">`, `docs/sdk/rust.md`, `sdk/python/`                 |
| A2A CLI (`a2a`) commands and `--echo`/`--exec` server modes              | `<file path="docs/blog/posts/introducing-a2a-cli.md">`                               |

When the local bundle appears stale, check the upstream index at `https://a2a-protocol.org/llms.txt`.

## Architecture and lifecycle

A2A standardizes agent-to-agent delegation without exposing internal agent state (complementary to MCP, which connects agents to tools and data). Clients discover an agent via its Agent Card, select a binding from `supportedInterfaces`, and drive work through `Task` and `Message` exchanges.

```mermaid
sequenceDiagram
    participant Client
    participant Agent

    Client->>Agent: GET /.well-known/agent-card.json
    Agent-->>Client: AgentCard (supportedInterfaces, capabilities, skills, securitySchemes)
    opt Authenticated extended card
        Client->>Agent: GetExtendedAgentCard
        Agent-->>Client: Extended AgentCard
    end
    Client->>Agent: SendMessage or SendStreamingMessage (A2A-Version, message)
    loop While task is active (streaming)
        Agent-->>Client: StreamResponse (task, statusUpdate, or artifactUpdate)
    end
    alt Interrupted (TASK_STATE_INPUT_REQUIRED or TASK_STATE_AUTH_REQUIRED)
        Client->>Agent: SendMessage (same taskId and contextId)
    end
    opt Async inspection or cancellation
        Client->>Agent: GetTask / SubscribeToTask / CancelTask
        Agent-->>Client: Task or StreamResponse
    end
```

## Core data model (v1.0)

All JSON bindings use **camelCase** field names, **SCREAMING_SNAKE_CASE** ProtoJSON enum values, and ISO 8601 UTC timestamps (`YYYY-MM-DDTHH:mm:ss.sssZ`).

### Agent Card and discovery

Publish the public Agent Card at `https://{host}/.well-known/agent-card.json` with HTTP `Cache-Control` and `ETag` headers. Required fields: `name`, `description`, `supportedInterfaces`, `version`, `capabilities`, `defaultInputModes`, `defaultOutputModes`, and `skills`.

```json
{
  "name": "Invoice Agent",
  "description": "Validates and summarizes supplier invoices.",
  "version": "1.0.0",
  "supportedInterfaces": [
    {
      "url": "https://agent.example.com/a2a",
      "protocolBinding": "JSONRPC",
      "protocolVersion": "1.0"
    }
  ],
  "capabilities": {
    "streaming": true,
    "pushNotifications": false,
    "extendedAgentCard": false
  },
  "defaultInputModes": ["text/plain", "application/json"],
  "defaultOutputModes": ["text/plain", "application/json"],
  "skills": [
    {
      "id": "validate-invoice",
      "name": "Validate invoice",
      "description": "Checks totals, tax lines, and purchase order references.",
      "tags": ["finance", "invoices"]
    }
  ]
}
```

- `supportedInterfaces` is ordered with the preferred binding first. Standard `protocolBinding` values are `JSONRPC`, `GRPC`, and `HTTP+JSON`; custom bindings use a URI.
- When `AgentInterface.tenant` is set, include that opaque `tenant` value in every request message (or `/{tenant}` path prefix in REST).
- Sign Agent Cards with RFC 7515 detached JWS entries in `signatures[]`, computed over the RFC 8785 (JCS) canonical JSON of the card excluding `signatures`.
- Sensitive skills or endpoints belong in `GetExtendedAgentCard` (`capabilities.extendedAgentCard: true`) behind authentication rather than in the public card.

### Task, Message, unified Part, and Artifact

- **Task (`id`, `contextId`, `status`, `artifacts`, `history`, `metadata`)**: Simple literal IDs (UUIDs), not compound resource paths. `contextId` groups multi-turn tasks and messages; if a client supplies both `taskId` and `contextId`, they must match.
- **TaskState**: Active states are `TASK_STATE_SUBMITTED` and `TASK_STATE_WORKING`. Terminal states are `TASK_STATE_COMPLETED`, `TASK_STATE_FAILED`, `TASK_STATE_CANCELED`, and `TASK_STATE_REJECTED`. Interrupted states are `TASK_STATE_INPUT_REQUIRED` and `TASK_STATE_AUTH_REQUIRED`.
- **Message (`messageId`, `role`, `parts`, optional `contextId`, `taskId`, `extensions`, `referenceTaskIds`, `metadata`)**: `role` is `ROLE_USER` or `ROLE_AGENT`.
- **Unified Part (`oneof content`)**: Discriminate by member presence rather than a `kind` field. Set exactly one of `text` (string), `raw` (base64 bytes in JSON), `url` (file URI), or `data` (arbitrary JSON value), plus optional `mediaType`, `filename`, and `metadata`.
- **SendMessageResponse and StreamResponse**: Discriminate by wrapper member name: `task` or `message` for `SendMessageResponse`; `task`, `message`, `statusUpdate` (`TaskStatusUpdateEvent`), or `artifactUpdate` (`TaskArtifactUpdateEvent` with `append` and `lastChunk`) for `StreamResponse`. `TaskStatusUpdateEvent` has no `final` field; stream closure marks completion or interruption.

## Protocol bindings, operations, and errors

Every supported binding must provide identical semantics, capability checks, and authentication.

### Service parameters and headers

Send standard service parameters as HTTP headers (JSON-RPC and HTTP+JSON) or gRPC metadata:

- `A2A-Version`: Protocol version requested by the client (for example `1.0`). Return `VersionNotSupportedError` when unsupported.
- `A2A-Extensions`: Comma-separated list of extension URIs requested by the client. If an extension marked `required: true` in `AgentCard.capabilities.extensions` is missing, return `ExtensionSupportRequiredError`.
- Content types: `application/json` for JSON-RPC requests/responses, `application/a2a+json` for HTTP+JSON/REST and webhook push notifications, and `text/event-stream` for SSE streams.

### Operations across bindings

All REST paths omit `/v1` and accept an optional `/{tenant}` prefix. Query parameters on `GET` and `DELETE` endpoints use `camelCase` (`contextId`, `pageSize`, `pageToken`, `historyLength`).

| Operation                       | JSON-RPC and gRPC Method           | HTTP+JSON/REST Endpoint                                   |
| ------------------------------- | ---------------------------------- | --------------------------------------------------------- |
| Send message                    | `SendMessage`                      | `POST /message:send`                                      |
| Send streaming message          | `SendStreamingMessage`             | `POST /message:stream`                                    |
| Get task                        | `GetTask`                          | `GET /tasks/{id}`                                         |
| List tasks (cursor paginated)   | `ListTasks`                        | `GET /tasks`                                              |
| Cancel task                     | `CancelTask`                       | `POST /tasks/{id}:cancel`                                 |
| Subscribe to non-terminal task  | `SubscribeToTask`                  | `GET /tasks/{id}:subscribe` (`POST` in spec section 11.3) |
| Create push notification config | `CreateTaskPushNotificationConfig` | `POST /tasks/{taskId}/pushNotificationConfigs`            |
| Get push notification config    | `GetTaskPushNotificationConfig`    | `GET /tasks/{taskId}/pushNotificationConfigs/{id}`        |
| List push notification configs  | `ListTaskPushNotificationConfigs`  | `GET /tasks/{taskId}/pushNotificationConfigs`             |
| Delete push notification config | `DeleteTaskPushNotificationConfig` | `DELETE /tasks/{taskId}/pushNotificationConfigs/{id}`     |
| Get authenticated extended card | `GetExtendedAgentCard`             | `GET /extendedAgentCard`                                  |

Note: `specification/a2a.proto` defines `SubscribeToTask` as `GET /tasks/{id}:subscribe` while `docs/specification.md` sections 5.3 and 11.3 list `POST /tasks/{id}:subscribe`. Because `a2a.proto` is normative, verify which verb the target SDK or server binds before hand-crafting raw REST calls.

### Capability gates and A2A error mappings

Validate optional capabilities before executing operations: reject streaming calls when `capabilities.streaming` is false (`UnsupportedOperationError`), push config calls when `capabilities.pushNotifications` is false (`PushNotificationNotSupportedError`), and extended card calls when `capabilities.extendedAgentCard` is false (`UnsupportedOperationError`) or not configured (`ExtendedAgentCardNotConfiguredError`). Scope `GetTask` and `ListTasks` strictly to the authenticated caller without leaking whether hidden tasks exist.

| A2A Error                             | JSON-RPC | gRPC Status           | HTTP  | `ErrorInfo.reason`                   |
| ------------------------------------- | -------- | --------------------- | ----- | ------------------------------------ |
| `TaskNotFoundError`                   | `-32001` | `NOT_FOUND`           | `404` | `TASK_NOT_FOUND`                     |
| `TaskNotCancelableError`              | `-32002` | `FAILED_PRECONDITION` | `400` | `TASK_NOT_CANCELABLE`                |
| `PushNotificationNotSupportedError`   | `-32003` | `FAILED_PRECONDITION` | `400` | `PUSH_NOTIFICATION_NOT_SUPPORTED`    |
| `UnsupportedOperationError`           | `-32004` | `FAILED_PRECONDITION` | `400` | `UNSUPPORTED_OPERATION`              |
| `ContentTypeNotSupportedError`        | `-32005` | `INVALID_ARGUMENT`    | `400` | `CONTENT_TYPE_NOT_SUPPORTED`         |
| `InvalidAgentResponseError`           | `-32006` | `INTERNAL`            | `500` | `INVALID_AGENT_RESPONSE`             |
| `ExtendedAgentCardNotConfiguredError` | `-32007` | `FAILED_PRECONDITION` | `400` | `EXTENDED_AGENT_CARD_NOT_CONFIGURED` |
| `ExtensionSupportRequiredError`       | `-32008` | `FAILED_PRECONDITION` | `400` | `EXTENSION_SUPPORT_REQUIRED`         |
| `VersionNotSupportedError`            | `-32009` | `FAILED_PRECONDITION` | `400` | `VERSION_NOT_SUPPORTED`              |

Include a ProtoJSON `google.rpc.ErrorInfo` entry in JSON-RPC `error.data[]`, HTTP `error.details[]` (`google.rpc.Status`), or gRPC status details with `"@type": "type.googleapis.com/google.rpc.ErrorInfo"`, `reason`, and `"domain": "a2a-protocol.org"`.

## Streaming, push notifications, and security

- **Blocking vs async `SendMessage`**: `configuration.returnImmediately` defaults to `false`, meaning the server waits until the task reaches a terminal or interrupted state. Set `returnImmediately: true` to return immediately after task creation and follow updates via polling (`GetTask`), SSE (`SubscribeToTask`), or webhooks.
- **SSE streaming**: `SendStreamingMessage` and `SubscribeToTask` return HTTP `200` with `Content-Type: text/event-stream`. In JSON-RPC, each SSE `data:` line is a JSON-RPC 2.0 response wrapping a `StreamResponse`; in REST, each `data:` line is a raw `StreamResponse`. Calling `SubscribeToTask` on a terminal task must return `UnsupportedOperationError`.
- **Push notifications**: Register a `TaskPushNotificationConfig` inline in `SendMessageConfiguration` or via `CreateTaskPushNotificationConfig`. Deliveries POST a `StreamResponse` body with `Content-Type: application/a2a+json` and the configured `AuthenticationInfo` (`scheme`, `credentials`). Servers must validate webhook URLs against SSRF (allowlists, egress controls, ownership verification); receivers must verify sender credentials and `token`, enforce replay protection, and return HTTP 2xx idempotently.
- **Authentication**: Require HTTPS/TLS in production. Declare OpenAPI 3.2 security schemes (`apiKeySecurityScheme`, `httpAuthSecurityScheme`, `oauth2SecurityScheme`, `openIdConnectSecurityScheme`, `mtlsSecurityScheme`) in `AgentCard`. For OAuth 2.0, use `authorizationCode` (with `pkceRequired: true` for public clients), `clientCredentials`, or `deviceCode` (RFC 8628); treat `implicit` and `password` flows as deprecated.

## v0.3 to v1.0 breaking changes checklist

When reviewing or migrating existing A2A code, confirm every v1.0 change is applied:

- Operations use PascalCase names (`SendMessage`, `SendStreamingMessage`, `GetTask`, `ListTasks`, `CancelTask`, `SubscribeToTask`, `GetExtendedAgentCard`, `*TaskPushNotificationConfig`) instead of `message/send` or `tasks/*`.
- `Part` uses unified `oneof content` (`text`, `raw`, `url`, `data`) and `mediaType` instead of `kind`, `TextPart`/`FilePart`/`DataPart`, `file.fileWithUri`, or `mimeType`.
- `StreamResponse` wraps events under `task`, `message`, `statusUpdate`, or `artifactUpdate` with no `kind` or `final` fields.
- Enums use `TASK_STATE_*` and `ROLE_*` strings instead of lowercase or kebab-case values.
- `AgentCard` moves `url`, `preferredTransport`, `additionalInterfaces`, and `protocolVersion` into `supportedInterfaces[]`, and moves `supportsAuthenticatedExtendedCard` to `capabilities.extendedAgentCard`.
- `ListTasks` uses cursor pagination (`pageToken`, `pageSize`, `nextPageToken`) and HTTP errors use `google.rpc.Status` (`application/a2a+json` or `application/json`) instead of RFC 9457 `application/problem+json`.

## SDKs and testing with the A2A CLI

Official v1.0 SDK repositories (see `<file path="docs/sdk/index.md">`):

| Language      | Package / Artifact   | Repository              |
| ------------- | -------------------- | ----------------------- |
| Python        | `a2a-sdk` (PyPI)     | `a2aproject/a2a-python` |
| JavaScript/TS | `@a2a-js/sdk` (npm)  | `a2aproject/a2a-js`     |
| Go            | `a2a-go`             | `a2aproject/a2a-go`     |
| Java          | `a2a-java`           | `a2aproject/a2a-java`   |
| C#/.NET       | `A2A` (NuGet)        | `a2aproject/a2a-dotnet` |
| Rust          | `a2a-lf` (crates.io) | `a2aproject/a2a-rs`     |

Use the official **`a2a` CLI** (`a2aproject/a2a-cli`) to inspect Agent Cards, send test messages, stream events, or stand up a local echo/script test server:

```bash
# Discover an Agent Card
a2a card get https://agent.example.com

# Send a blocking message or stream live updates
a2a send -a https://agent.example.com "Summarize this invoice"
a2a send -a https://agent.example.com --stream "Summarize this invoice"

# Stand up a local echo server or wrap a stdin/stdout script for testing
a2a server --echo --port 8080
a2a server --exec "python3 -u agent.py" --chunk=$'\n' --port 8080
```

## Completion criteria

- Every RPC method name, JSON field name (`camelCase`), enum constant (`TASK_STATE_*`, `ROLE_*`), and `REQUIRED` field matches `<file path="specification/a2a.proto">` in `resources/auto/llms-full.txt`.
- The Agent Card serves valid JSON at `/.well-known/agent-card.json` with `supportedInterfaces[]` (`url`, `protocolBinding`, `protocolVersion`) and accurate `capabilities` flags.
- Unsupported optional capabilities (`streaming`, `pushNotifications`, `extendedAgentCard`, required extensions) return the mapped A2A error code and `google.rpc.ErrorInfo` payload with `domain: "a2a-protocol.org"`.
- Push notification senders enforce SSRF protections and webhook authentication; receivers validate credentials/tokens and handle duplicate deliveries idempotently.
- Agent discovery, blocking or streaming `SendMessage`, and task status transitions pass automated SDK tests or live verification via `a2a card get` and `a2a send`.

