+++
title = "developers-model-capabilities-audio-speech-to-speech-sip"
[extra]
skill = false
category = "engineering"
mermaid = false
skill_name = "xai"
+++

#### Speech to Speech API

# SIP phone calls

Connect a SIP trunk from your carrier, contact center, or PBX, and Grok answers the calls with the Speech to Speech API. Your server gets a webhook for each call and runs it over the same WebSocket API as any other session.

## How it works

1. Your SIP provider sends the call to `sip.voice.x.ai`.
2. SpaceXSI sends a signed `realtime.call.incoming` webhook to your server.
3. Your server opens a WebSocket for the call and configures the session.
4. Grok talks with the caller. Your server can transfer the call or hang up at any time.

## Register a phone number

Register the number you own and the URL that should receive the webhook. Use `origin: "byo_trunk"`.

Protect the number with an IP allowlist, digest credentials, or both. An allowlist accepts calls only from your provider's SIP signaling ranges, given as IPv4 CIDR ranges of `/16` or narrower. Digest credentials are a username and password that your provider sends with each call.

The response includes the webhook's signing secret. Store it now; SpaceXSI returns it only once. The digest password is never returned.

```json customLanguage="json"
{
  "phone_number": {
    "phone_number_id": "phone_abc123",
    "phone_number": "+18005550199",
    "origin": "byo_trunk",
    "sip_host": "sip.voice.x.ai"
  },
  "webhook": {
    "webhook_id": "wh_abc123",
    "dispatch_signing_secret": "whsec_..."
  }
}
```

## Connect your SIP provider

Route calls for the number to this SIP URI, with `{number}` replaced by the registered number:

`sip:{number}@sip.voice.x.ai;transport=tls`

| Setting | Value |
| --- | --- |
| Transport | TLS on port `5061`. Use TCP on port `5060` (`;transport=tcp`) if your provider has no TLS. |
| Number format | E.164, for example `+18005550199`. It must match the registered number. |
| Codecs | G.711 μ-law, G.711 A-law, and G.722 |
| Authentication | The allowlist or credentials you registered |

We recommend TLS. Over UDP, a SIP message larger than the network's maximum packet size can be fragmented or dropped, and the call then fails to connect.

### Twilio

1. In the Twilio Console, go to **Voice** → **Elastic SIP Trunking** and create a trunk.
2. Under **Origination**, add the origination URI `sip:{number}@sip.voice.x.ai;transport=tls`.
3. Assign your Twilio number to the trunk.
4. To transfer calls, turn on call transfer in the trunk's general settings.

### Telnyx

1. In the Telnyx Portal, go to **Voice Suite** → **SIP Trunking** and create an FQDN SIP connection.
2. Under **Authentication and Routing**, add `sip.voice.x.ai` as the primary FQDN on port `5061` with record type `A`, and set the transport to **TLS**.
3. Under **Inbound settings**, set the destination number format to **E.164**.
4. Turn on only G.711 μ-law, G.711 A-law, and G.722. Extra codecs make the call setup message larger and aren't used.
5. Assign your number to the connection.

### Plivo

1. In the Plivo Console, go to **SIP Trunking** and create an inbound trunk.
2. Create a URI with the FQDN `sip.voice.x.ai`.
3. Assign your number to the trunk.

### Bandwidth

1. In the Bandwidth Console, go to **SIP Trunking** and create a trunk.
2. Choose **UDP** without credentials.
3. Set the destination to `sip:{number}@sip.voice.x.ai`.
4. Assign your number to the trunk.

### Other providers and PBXs

Create an outbound route or SIP trunk that sends calls to `sip:{number}@sip.voice.x.ai;transport=tls`, using the settings in the table above.

## Handle the incoming-call webhook

When someone calls the number, SpaceXSI sends a `POST` request to your webhook URL:

```json customLanguage="json"
{
  "object": "event",
  "id": "evt_123",
  "type": "realtime.call.incoming",
  "created_at": 1750000000,
  "data": {
    "call_id": "00000000-0000-0000-0000-000000000000",
    "sip_headers": [
      { "name": "From", "value": "+14155550100" },
      { "name": "To", "value": "+18005550199" }
    ],
    "metadata": {}
  }
}
```

`sip_headers` holds the caller's number, the dialed number, and the other SIP headers your provider sent.

The request is signed with the [Standard Webhooks](https://www.standardwebhooks.com/) scheme in the `webhook-id`, `webhook-timestamp`, and `webhook-signature` headers. Verify it with your signing secret and the raw request body before you trust it. The `standardwebhooks` libraries do this for you and raise an error when the signature doesn't match.

```python customLanguage="pythonWithoutSDK"
import os
from standardwebhooks import Webhook

webhook = Webhook(os.environ["XAI_WEBHOOK_SECRET"])

def get_call_id(body: bytes, headers: dict[str, str]) -> str:
    event = webhook.verify(body, headers)
    return event["data"]["call_id"]
```

```javascript customLanguage="javascriptWithoutSDK"
import { Webhook } from "standardwebhooks";

const webhook = new Webhook(process.env.XAI_WEBHOOK_SECRET);

export function getCallId(body, headers) {
  const event = webhook.verify(body, headers);
  return event.data.call_id;
}
```

Return a `2xx` response, then join the call.

## Join the call

Open `wss://api.x.ai/v1/realtime?call_id={call_id}` with your API key. Send `session.update` to configure the agent, then `response.create` when it should start speaking.

From there it is a normal [Speech to Speech API](/developers/model-capabilities/audio/speech-to-speech) session. SpaceXSI carries the audio between the caller and the model, so your server doesn't stream audio. Each call accepts one WebSocket; a second connection with the same `call_id` returns `409`.

```python customLanguage="pythonWithoutSDK"
import asyncio
import json
import os
import websockets

async def join_call(call_id: str):
    async with websockets.connect(
        f"wss://api.x.ai/v1/realtime?call_id={call_id}",
        additional_headers={"Authorization": f"Bearer {os.environ['XAI_API_KEY']}"},
    ) as ws:
        await ws.send(json.dumps({
            "type": "session.update",
            "session": {
                "voice": "eve",
                "instructions": "You are a helpful phone support agent.",
                "turn_detection": {"type": "server_vad"},
            },
        }))
        await ws.send(json.dumps({"type": "response.create"}))

        async for message in ws:
            event = json.loads(message)
            print(event["type"])

asyncio.run(join_call("00000000-0000-0000-0000-000000000000"))
```

```javascript customLanguage="javascriptWithoutSDK"
import WebSocket from "ws";

const callId = "00000000-0000-0000-0000-000000000000";
const ws = new WebSocket(`wss://api.x.ai/v1/realtime?call_id=${callId}`, {
  headers: { Authorization: `Bearer ${process.env.XAI_API_KEY}` },
});

ws.on("open", () => {
  ws.send(JSON.stringify({
    type: "session.update",
    session: {
      voice: "eve",
      instructions: "You are a helpful phone support agent.",
      turn_detection: { type: "server_vad" },
    },
  }));
  ws.send(JSON.stringify({ type: "response.create" }));
});

ws.on("message", data => {
  const event = JSON.parse(data.toString());
  console.log(event.type);
});
```

To continue the conversation on a later call, turn on [session resumption](/developers/model-capabilities/audio/speech-to-speech#session-resumption) on both connections and pass the first call's `call_id` as `conversation_id`.

## Transfer a call

Send the caller to another number or SIP address with `refer`. Use `tel:` with an E.164 number, or a `sip:` URI. Your provider must allow transfers on the trunk.

```bash customLanguage="bash"
curl -X POST "https://api.x.ai/v1/realtime/calls/$CALL_ID/refer" \
  -H "Authorization: Bearer $XAI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"target_uri": "tel:+14155550123"}'
```

The request returns when the transfer finishes. A `200` means the call was transferred. If the transfer fails, the caller stays on the call and the session keeps running, so the agent can tell them what happened.

| Status | Meaning |
| --- | --- |
| `200` | The call was transferred. |
| `400` | `target_uri` isn't a `tel:` or `sip:` URI. |
| `404` | No active SIP call has this `call_id`. |
| `409` | Your provider or the destination refused the transfer. The body gives the SIP status. |
| `502` | The transfer failed for another reason. |
| `504` | The transfer timed out. |

```json customLanguage="json"
{
  "error": "transfer rejected by downstream: SIP 403 Forbidden"
}
```

## Hang up

End the call with `hangup`. It is safe to retry: if the call has already ended, the request still succeeds.

```bash customLanguage="bash"
curl -X POST "https://api.x.ai/v1/realtime/calls/$CALL_ID/hangup" \
  -H "Authorization: Bearer $XAI_API_KEY"
```

## Phone keypad (DTMF)

When the caller presses keys, SpaceXSI collects the digits and sends them to the model as text. The digits go to the model when the caller presses `#`, after 2.5 seconds without a keypress, or when the caller starts speaking.

Your WebSocket also gets an event for each keypress:

```json customLanguage="json"
{
  "type": "input_audio_buffer.dtmf_event_received",
  "event": "5",
  "received_at": 1730000000
}
```

To let the agent press keys, for example to get through a phone menu, add `{"type": "function", "name": "send_dtmf"}` to `tools` in `session.update`. Leave out `parameters`. SpaceXSI supplies the schema and plays the tones, so don't reply to `send_dtmf` function calls.

Keypad events and `send_dtmf` work only on SIP calls.

## Remove a phone number

Delete the number when SpaceXSI should stop answering it. The number stays in your carrier account. To find `phone_number_id`, list your numbers:

```bash customLanguage="bash"
curl "https://api.x.ai/v2/phone-numbers" \
  -H "Authorization: Bearer $XAI_API_KEY"
```

```bash customLanguage="bash"
curl -X DELETE "https://api.x.ai/v2/phone-numbers/phone_abc123" \
  -H "Authorization: Bearer $XAI_API_KEY"
```

A successful delete returns `204`. See the [Voice API reference](/developers/rest-api-reference/inference/voice) for every field.


