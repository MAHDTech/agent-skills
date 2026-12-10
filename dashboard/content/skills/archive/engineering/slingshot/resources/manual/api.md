+++
title = "api"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "slingshot"
archived = "2026-12-10"
source_url = "https://github.com/MAHDTech/agent-skills/tree/main/skills-archive/engineering/slingshot"
+++

# Slingshot read-only REST API (`/api/v1`)

All endpoints are served read-only by `slingshot-dashboard` (default `http://127.0.0.1:8081`). Private manifests, checkout paths, operation payloads, SSH pins, secret values, and raw subprocess logs are never returned. Unknown or out-of-range query parameters return `400 Bad Request` with a JSON error body.

## Endpoints

| Method and path | Purpose | Key query parameters | Formats |
| :-------------- | :------ | :------------------- | :------ |
| `GET /healthz` | Verify dashboard HTTP listener and read-only SQLite access | none | plain text |
| `GET /api/v1` | Live discovery index of endpoints, filters, and formats | `format` | `json`, `text` |
| `GET /api/v1/status` | Fleet indicator (24h), pause state, active run, retention counts, totals | `format` | `json`, `text` |
| `GET /api/v1/boot` | Paginated PXE/iPXE boot observations plus `waiting_total` | `mac`, `host_id`, `phase`, `registered`, `q`, `offset`, `limit` (1-500) | `json` |
| `GET /api/v1/machines` | Registered fleet inventory synthesized from boot, rollout, and maintenance state | `status`, `in_maintenance`, `enrolled`, `q`, `offset`, `limit` (1-500), `format` | `json`, `text` |
| `GET /api/v1/secrets` | Value-free SecretSpec reconciliation metadata per `(host_id, set_name)` | `host`, `set`, `status` (`synced`\|`unchanged`\|`degraded`\|`failed`), `cursor`, `limit` (1-200), `format` | `json`, `text` |
| `GET /api/v1/runs` | Paginated retained rollout and installation runs | `phase`, `purpose`, `active`, `offset`, `limit` (1-100), `format` | `json`, `text` |
| `GET /api/v1/runs/{run_id}` | Single-run detail (summary, hosts, batches, builds, recent events) | `event_limit` (1-500), `format` | `json`, `text` |
| `GET /api/v1/hosts` | Host progress for the active run or a specific `run_id` | `run_id`, `host_id`, `phase`, `offset`, `limit` (1-500) | `json` |
| `GET /api/v1/batches` | Paginated batch history | `run_id`, `phase`, `offset`, `limit` (1-100) | `json` |
| `GET /api/v1/builds` | Paginated builder activity and unresolved build recovery flags | `run_id`, `host_id`, `builder_id`, `state`, `needs_recovery`, `offset`, `limit` (1-500) | `json` |
| `GET /api/v1/events` | Filtered event and notification log (newest first by default) | `window` (`24h`\|`all`), `since`, `until`, `severity`, `min_severity`, `source`, `run_id`, `host_id`, `before`, `after`, `limit` (1-500), `format` | `json`, `jsonl`, `text` |

## Cursor headers

- `/api/v1/events` returns `x-next-before` (pass as `?before=` to page older events) and `x-next-after` (pass as `?after=` to poll newer events in ascending order).
- `/api/v1/secrets` returns `x-next-cursor` (`<host>:<set>`) for keyset pagination.

## Text event line format

```text
2026-12-01T09:35:30Z [error] worker id=42 run=run-0455... host=node-01: <summary>
```

