# Write the PRD and implementation plan

Type: task
Status: resolved
Blocked by: 01, 03, 04, 05, 06, 07, 08, 09, 11, 12

## Question

With every decision above resolved, write the two destination documents plus the ADRs the docs-structure answer calls for, and link them from the map.

## Answer

Written and indexed:

- `docs/prd/0001-member-authorization-toggle.md` — 12 sections; §8 failure table from [Decide failure and state semantics](06-failure-and-state-semantics.md), §7 secret handling from [Decide how the API token is stored and unlocked](03-token-storage-policy.md), §10 acceptance criteria AC1–AC16 mapping one-to-one onto the decisions.
- `docs/plans/0001-member-authorization-toggle.md` — workspace layout, dependency table with reasons, four milestones each with acceptance criteria, risk table, and the development loop against the mock.
- `docs/adr/0001-token-storage-in-secret-service.md` and `docs/adr/0002-toggle-commits-after-confirmation.md`, both indexed in `docs/adr/README.md`.

No section assumes anything that is not written in a resolved ticket. Vocabulary matches `GLOSSARY.md` (*authorize*, *deauthorize*, *member*, *node ID*), with one deliberate addition: the document uses "authorized" only, never "enabled" or "active". The map is complete: every ticket is closed, and the fog that remains belongs to efforts beyond this destination.
