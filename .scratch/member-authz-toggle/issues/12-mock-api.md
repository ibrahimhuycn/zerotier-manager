# Decide the mock API's role and shape

Type: grilling
Status: resolved
Blocked by: —

## Question

The dev wants a mock API built from the spec so testing and UI work need no live ZeroTier account. What shape and scope?

## Answer

**A workspace member `mock/` (axum), built and shipped with the app's source.**

**Coverage:** exactly the four calls the app makes — `GET /status`, `GET /network`, `GET /network/{networkID}/member`, `POST /network/{networkID}/member/{memberID}` — plus `GET /network/{networkID}` for completeness. Users, orgs, invitations and member deletion are **not** implemented; the app never calls them, and implementing them would be untested code pretending to be a contract.

**Fidelity to the spec's quirks:**

- list responses are bare JSON **arrays**, not envelopes (the spec declares no schema for them)
- `POST` merges only the fields present, so `{"config":{"authorized":true}}` preserves name, IPs and everything else
- `authorized` persists and flips `lastAuthorizedTime` / `lastDeauthorizedTime`
- `memberID` is the 10-hex node ID; unknown IDs return `404` with no body
- `lastSeen` is served as an ephemeral field and can be forced to `0` by a fault flag
- any token of ≥32 characters is accepted; the literal token `invalid` returns `401`

**Fault injection:** request header `X-Mock-Fault: 401|403|404|429|500|offline` applies to that single request, so every failure class in the semantics ticket can be reproduced by hand from the UI.

**Fixtures:** three networks — "Home lab" private with 12 members (mixed authorized state, one unnamed, one with several IPs, one never seen), "Guest wifi" public with 4 members, "Empty net" with 0 members. Seeded in memory, reset by `POST /__mock__/reset`.

**Pointing the app at it:** `ZEROTIER_API_BASE_URL=http://127.0.0.1:9000`, already part of the API client's shape.

**Scope and split:** the mock is **milestone 1 of the implementation plan**, built alongside the app (not before the documents). `wiremock` remains the tool for the client's own unit tests; the mock server is for manual UI runs and end-to-end checks, and doubles as the source of demo screenshots for the PRD.
