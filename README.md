# naDRiakr

Riak-inspired storage substrate for LLM memory.

Current status:

- Phase A single-node daemon
- ring -> partition -> vnode routing
- durable local write through `KvEngine`
- direct KV API and agent API
- future-ready shape for replication, handoff, and repair

## Run

```powershell
cd S:\tools\codex\naDRiakr
cargo run -p am_app
```

Default bind:

- `127.0.0.1:18080`

Optional environment variables:

- `AM_APP_BIND=127.0.0.1:19090`
- `OLLAMA_ENDPOINT=http://127.0.0.1:11434`
- `OLLAMA_MODEL=mistral:latest`
- `AM_SEED_DEMO=1`

## Endpoints

- `GET /health`
- `POST /kv/put`
- `POST /kv/get`
- `POST /kv/delete`
- `POST /kv/scan`
- `POST /memory/turns`
- `POST /memory/episodes`
- `POST /agent/solve`

## Examples

Health:

```powershell
Invoke-RestMethod http://127.0.0.1:18080/health
```

KV put:

```powershell
Invoke-RestMethod -Method Post `
  -Uri http://127.0.0.1:18080/kv/put `
  -ContentType 'application/json' `
  -Body '{"cf":"agent_state","key":"demo-key","value":"demo-value","routing_key":"demo-key"}'
```

KV get:

```powershell
Invoke-RestMethod -Method Post `
  -Uri http://127.0.0.1:18080/kv/get `
  -ContentType 'application/json' `
  -Body '{"cf":"agent_state","key":"demo-key","routing_key":"demo-key"}'
```

Agent solve:

```powershell
Invoke-RestMethod -Method Post `
  -Uri http://127.0.0.1:18080/agent/solve `
  -ContentType 'application/json' `
  -Body '{"prompt":"Summarize the Riak-inspired storage direction in 3 bullets.","user_id":"demo-user","recall_tag":"riak","session_id":"session-http"}'
```
