# Decide failure and state semantics

Type: grilling
Status: resolved
Blocked by: 05

## Question

Does the switch move **optimistically** (flip now, roll back on failure) or **pessimistically** (flip only after the `200`)? And for each failure, what does the user see and what happens to the switch?

## Answer

**Pessimistic commit, authoritative render.** No optimistic UI anywhere.

On toggle: that row's switch is disabled and a small spinner appears in its place; the switch moves only after a `200`, and the row is then re-rendered from the **returned `Member`**, not from the requested value — so `lastAuthorizedTime` / `lastDeauthorizedTime` come from the server. One in-flight write per row; other rows stay live, and no global lock is taken. If a `200` returns an `authorized` value different from what was requested, the row shows the server's value and a toast says the server did not apply the change.

| Situation | UI | Switch |
|---|---|---|
| `401` | The persistent "Token rejected" banner from [Decide token entry, validation and lifecycle](04-token-provisioning-lifecycle.md); no toast | Reverts to truth, then disabled while the banner shows |
| `403` | Toast: "This token can't authorize members on this network (needs the authorize permission)" | Reverts to truth |
| `404` | Toast: "This member no longer exists" **and** a member-list refresh | Row disappears with the refresh |
| `429` | Toast: "Rate limited by ZeroTier — try again in a moment"; no automatic retry | Reverts to truth |
| `5xx` | Toast: "ZeroTier returned an error (500)" | Reverts to truth |
| Offline / network error | Toast: "No connection to ZeroTier" | Reverts to truth, re-enabled |
| Success | Row re-rendered from the response | Shows the server's value |

There is **no per-row "unknown" state**: the list read is the source of truth, and rows are disabled until it completes. Failures never replace the list with an error page — the list stays usable, because a failed write is not a failed read. A failed *list* load does use the error status page with Retry.

## Consequences

- No rollback logic exists, so no flicker and no divergence between what the switch shows and what the controller believes.
- ADR `docs/adr/0002-toggle-commits-after-confirmation.md` records this choice and the rejected optimistic alternative.
- Per-row writes mean the "authorize this one member" job takes one click plus one round-trip, which the API's `POST` supports naturally.
