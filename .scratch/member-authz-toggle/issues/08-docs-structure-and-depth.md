# Decide the docs structure and depth

Type: grilling
Status: resolved
Blocked by: —

## Question

What exactly lands in `docs/prd/`, `docs/plans/` and `docs/adr/`, at what depth, and which decisions earn an ADR?

## Answer

**PRD — `docs/prd/0001-member-authorization-toggle.md`**, following standard practice for a single-feature app:

1. Problem and context (what hurts today, with the relevant ZeroTier semantics)
2. Users and jobs (a ZeroTier network owner administering their own members)
3. Goals and non-goals
4. Scope (three surfaces: network list → member list → per-member toggle)
5. Flows: first run (token), network selection, member listing, toggling, error recovery
6. UX per screen: layout description, every state (loading, empty, error, in-flight toggle)
7. Security and secret handling (threat model, what is never logged or persisted)
8. Failure behaviour: a status-code table (`401/403/404/429/5xx/offline`) with what the user sees
9. Non-functional: startup time, no polling, accessibility, translatable strings from day one
10. Acceptance criteria: a testable checklist, one line each
11. Out of scope
12. Open questions — must be empty at handoff

Roughly 4 pages; every claim traceable to a resolved ticket.

**Plan — `docs/plans/0001-member-authorization-toggle.md`**: crate and module layout, dependency table with the reason each crate is present, four ordered milestones each with its own acceptance criteria and demoable result, and a risks section (spec's missing list schemas, keyring lock states, `a`-permission failures, large networks).

**Two ADRs**, in `docs/adr/`:
- `0001-token-storage-in-secret-service.md` — hard to reverse (changing stores migrates user data) and a real trade-off against app-password encryption.
- `0002-toggle-commits-after-confirmation.md` — the optimistic-vs-pessimistic choice, recorded once [Decide failure and state semantics](06-failure-and-state-semantics.md) settles it.

Everything else (widget choices, crate picks, filename conventions) stays in the plan; it is cheap to reverse and unsurprising.
