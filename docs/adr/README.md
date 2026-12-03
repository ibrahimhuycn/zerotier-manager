# Architecture decision records

## Index

| ADR | Decision | Status |
|---|---|---|
| [0001](0001-token-storage-in-secret-service.md) | Store the API token in the Secret Service, not a password-encrypted file | accepted |
| [0002](0002-toggle-commits-after-confirmation.md) | A toggle commits only after the server confirms | accepted |

## Format

`NNNN-<slug>.md`, sequential from `0001`, never reused. One paragraph is enough:

```md
# {Short title of the decision}

{1-3 sentences: the context, what we decided, and why.}
```

Optional, only when it earns its place: `Status:` (proposed | accepted | deprecated | superseded by ADR-NNNN), **Considered Options**, **Consequences**.

Offer an ADR only when the decision is hard to reverse, surprising without context, and the result of a real trade-off. Everything else stays in the PRD, the plan, or the ticket that settled it.
