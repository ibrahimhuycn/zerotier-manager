# Decide how the API token is stored and unlocked

Type: grilling
Status: resolved
Blocked by: 02

## Question

Given the research answer: store the token in the **Secret Service** (making `gnome-keyring` a stated runtime dependency) or in a **file encrypted with an app password** (Argon2id + XChaCha20-Poly1305, no daemon)?

Settle, in either case: the threat model being defended (stolen disk? other local users? an unlocked session? backups?), what the app does when the store is locked or the daemon is missing, whether the user ever types a password to unlock, and whether the token may live in memory beyond a single request.

## Answer

**Secret Service via `oo7` 0.7.3.** One item, created on first successful entry:

- attributes: `application=zerotier-manager`, `purpose=zerotier-central-api-token`, `user=<login name>`
- label: `ZeroTier Central API token`
- secret: the token, ≥32 characters

`gnome-keyring` becomes a **declared runtime dependency** (Fedora package `gnome-keyring`; installed automatically by the plan's setup step, or reported in a blocking error dialog with the exact `dnf install` command). No plaintext fallback exists, and no app-password fallback is offered: a missing or locked keyring is a blocking state with instructions, not a degraded mode.

**Threat model defended:** token at rest on disk, in backups, and against other unprivileged local users. **Not defended:** an unlocked, compromised desktop session, root, or a keylogger — the login keyring's own guarantee, inherited rather than re-implemented.

**Unlock:** the login keyring unlocks at session start via PAM; the user types nothing extra. If the keyring is locked (autologin), the app triggers the standard keyring unlock prompt and, if that fails, shows the blocking error.

**In memory:** the token is read from the keyring immediately before each API call, wrapped in a zeroizing secret type, and dropped as soon as the call completes. It is never cached for the process lifetime, never written to `config.toml`, never accepted as a `--token` CLI flag, and never included in log output or error text.

Rejected: an app password plus Argon2id + XChaCha20-Poly1305 file. It buys protection only against an unlocked-session threat that this threat model already excludes, and pays for it with a password prompt on every unlock plus hand-rolled nonce/salt/atomic-write correctness.
