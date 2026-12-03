# Decide what the single toggle acts on

Type: grilling
Status: resolved
Blocked by: —

## Question

Does the app act on **exactly one member pinned in configuration** (network ID + node ID typed once), or on **a list of a network's members** with one switch per row?

Whichever it is, settle: how the target is chosen or entered, whether it is validated against the API when saved, what happens when the pinned member does not exist yet, and whether more than one network is ever in view.

## Answer

**The app is a three-step browser, not a pinned target:**

1. It opens on the account's **network list** (`GET /network`).
2. Selecting a network shows **all its members with their details** (`GET /network/{networkID}/member`).
3. Each member row carries the authorize switch; toggling writes `config.authorized` for **that one member only** (`POST /network/{networkID}/member/{memberID}`).

Nothing is pinned in configuration; there is no single-member mode and no cross-network view.

Consequences the later tickets must carry:

- **Two reads, one write.** The token therefore needs read access to every network, and the `a` permission on whichever network the user toggles in. A network the token can see but not modify fails on write only, not on read.
- **The spec has no list schemas.** `GET /network` and `GET /network/{networkID}/member` declare a `200` with no `content`, so both response models are hand-derived (assume arrays of `Network` and `Member`). This is a plan risk, not a research question.
- **Member existence.** Members appear only after a node first contacts the controller, so a row can never be a "not seen yet" placeholder; a `404` during a toggle is a race (member deleted, or access lost), not a first-run condition.
- **Scale is now a design question.** A network can hold many members; the list widget and any search/filter belong to [Decide the member list's content, ordering and large-network behaviour](11-member-list-content.md).
- Configuration no longer holds a target — see [Decide the technical backbone for the plan](09-technical-backbone.md).
