+++
title = "developers-rest-api-reference-management-audit"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "xai"
+++

#### Management API

# Audit logs

***

## List audit events

`GET /audit/teams/{teamId}/events`

API endpoint for GET requests to /audit/teams/\{teamId}/events.

### Path Parameters

* `teamId` (string, required) — The team id to get events for.

### Query Parameters

* `pageSize` (integer) — The number of events to list per page.

* `pageToken` (string) — When querying the next page, the offset token.

* `eventFilter.userId` (string) — Filter events to this user only.

* `eventFilter.query` (string) — A general search term that is used for full-text description search.

* `eventFilter.eventId` (string) — Search for a specific event by id.

* `eventTimeFrom` (string) — Filter events from and/or to certain time (optional).

* `eventTimeTo` (string)

* `orderBy` ("TIME\_ASCENDING" | "TIME\_DESCENDING")

### Response Body

* `events` (array\\<object\>) — Requested events. Ordered by event\_time.

  * `eventTime` (string)

  * `eventId` (string) — Identifier to reference this log. Not bound to anything else in the system.

  * `description` (string) — Free form description of the event in English.

  * `user` (object)

    * `userId` (string) — User ID.

    * `email` (string) — User's email. May not always populated.

    * `profileImage` (string) — The key of the profile image under which it can be fetched from our assets server.

    * `givenName` (string) — User's given name.

    * `familyName` (string) — User's family name.

    * `profileImageUrl` (string) — The full URL path to the user's profile image.

* `nextPageToken` (string) — If there are more events, the token to be used to
  retrieve the next page of the search results.

\*\*Response example:\*\*

```json
{
  "events": [
    {
      "eventTime": "2025-01-15T10:30:00Z",
      "eventId": "550e8400-e29b-41d4-a716-446655440000",
      "description": "API key 'Production Key' was created",
      "user": {
        "userId": "user-123",
        "email": "admin@example.com",
        "givenName": "John",
        "familyName": "Doe"
      }
    }
  ],
  "nextPageToken": "550e8400-e29b-41d4-a716-446655440000"
}
```

## List model audit events

`GET /audit/teams/{filter.teamId}/model-events`

API endpoint for GET requests to /audit/teams/\{filter.teamId}/model-events.

### Path Parameters

* `filter.teamId` (string, required)

### Query Parameters

* `filter.apiKeyIds` (array\\<string\>)

* `filter.timeFrom` (string, required)

* `filter.timeTo` (string, required)

* `filter.requestIds` (array\\<string\>)

* `pageSize` (integer)

* `cursor` (string)

* `orderBy` ("TIME\_ASCENDING" | "TIME\_DESCENDING")

### Response Body

* `events` (array\\<object\>)

  * `eventId` (string)

  * `requestId` (string)

  * `apiKeyId` (string)

  * `timestamp` (string)

  * `rpcName` (string)

  * `rpcStatusCode` (string)

  * `rpcErrorMessage` (string)

  * `modelName` (string)

  * `inferredIp` (string)

  * `responseCount` (string)

  * `requestSizeBytes` (string)

  * `elapsedSec` (number)

  * `timeToFirstResponseSec` (number)

  * `meanInterResponseLatencySec` (number)

  * `timeToFirstTokenSec` (number)

  * `meanInterTokenLatencySec` (number)

  * `promptTokens` (string)

  * `cachedPromptTokens` (string)

  * `completionTokens` (string)

  * `totalTokens` (string)

  * `requestRateLimit` (string)

  * `requestRateRemaining` (string)

  * `tokenRateLimit` (string)

  * `tokenRateRemaining` (string)

  * `teamName` (string)

  * `reasoningEffort` (string)

  * `referrer` (string)

  * `responseFormat` (string)

  * `userId` (string)

  * `timeToResponseHeaders` (number)

* `nextCursor` (string)

* `totalCount` (string)

\*\*Response example:\*\*

```json
{
  "events": [
    {
      "eventId": "0b9c6f0e-5d6a-4c47-9a39-2f0e6f3c1a7e",
      "requestId": "5f2d8c1a-3b4e-4f6a-8d7c-9e0a1b2c3d4e",
      "apiKeyId": "8a1e2b3c-4d5f-4a6b-9c7d-0e1f2a3b4c5d",
      "timestamp": "2026-01-15T10:30:00Z",
      "rpcName": "Chat.GetCompletion",
      "rpcStatusCode": "Ok",
      "modelName": "grok-4",
      "inferredIp": "203.0.113.7",
      "responseCount": "1",
      "requestSizeBytes": "2048",
      "elapsedSec": 3.42,
      "promptTokens": "512",
      "completionTokens": "256",
      "totalTokens": "768",
      "teamName": "Example Team",
      "reasoningEffort": "default",
      "responseFormat": "default"
    }
  ],
  "nextCursor": "MTc2ODQ3MzAwMDAwMDAwMCw1ZjJkOGMxYS0zYjRlLTRmNmEtOGQ3Yy05ZTBhMWIyYzNkNGU=",
  "totalCount": "1"
}
```


