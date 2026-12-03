# Documentation

| Directory | Holds | Naming |
|---|---|---|
| `docs/api/` | Third-party contracts we build against, verbatim (no edits) | `<service>-api-spec-<version>.json` |
| `docs/prd/` | Product requirements: problem, scope, flows, UX, acceptance | `NNNN-<slug>.md` |
| `docs/plans/` | Implementation plans: layout, modules, milestones, risks | `NNNN-<slug>.md` |
| `docs/adr/` | Single-paragraph decisions that are hard to reverse | `NNNN-<slug>.md` |

Rules:

- Numbers are per-directory, sequential from `0001`, never reused.
- A PRD states *what* and *for whom*; a plan states *how* and *in what order*; an ADR states *why this and not the alternative*.
- ADRs are offered only when a decision is hard to reverse, surprising without context, **and** the result of a real trade-off. Most decisions stay in the PRD/plan text or a ticket answer.
- The wayfinder map and its decision tickets live outside `docs/`, in `.scratch/member-authz-toggle/`; they are working papers, not deliverables.
- `GLOSSARY.md` at the repo root is the only place vocabulary is defined. No implementation detail belongs in it.
