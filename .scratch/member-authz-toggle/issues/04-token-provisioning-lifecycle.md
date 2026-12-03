# Decide token entry, validation and lifecycle

Type: grilling
Status: resolved
Blocked by: 03

## Question

How does a token get in, get proven, get replaced, and get removed?

## Answer

**Entry.** First run shows a modal `Adw.Dialog` before the network list is rendered: a revealable password-style field (≥32 chars enforced client-side), a **Test token** button that calls `GET /status`, and a status line. On success the dialog shows the account's email (from `Status.user.email`) and the server version, then writes the token to the keyring on **Store**. Nothing is written before a successful validation, and the dialog cannot be dismissed into the app without a token.

**Creation is out of band.** The user mints the token in ZeroTier Central's own UI. The app never calls `POST /user/{userID}/token`: it would need a user ID, would mint an additional token, and the response is unrecoverable if lost.

**Lifecycle.** The headerbar menu offers **Replace token…** (opens the same dialog empty; a success overwrites the single keyring item) and **Remove token** (deletes the keyring item and returns the app to first run). One token per account; no multi-account support.

**Failures.**

- `401` mid-session (revoked or wrong): a persistent `Adw.Banner` — "Token rejected" with a **Fix** action that opens the replace dialog — and all API calls are blocked while it is shown. Never a modal, never a crash.
- `403`: treated as a permissions problem, not a token problem — "This token cannot change members on this network (needs the authorize permission)".
- Keyring missing or locked at launch: a blocking status page with the exact `dnf install gnome-keyring` command, and a **Retry** action after unlocking.

**Exposure.** The token value is never displayed again after entry, never placed in the window title, clipboard, or a log line, and never written to `config.toml`. Validation is not cached beyond the session: afterwards the app trusts the result of each call.
