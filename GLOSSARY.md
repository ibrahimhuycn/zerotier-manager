# ZeroTier member authorization toggle

A GNOME app that flips one ZeroTier network member's authorization on and off.

## Language

**Member**:
A host record the network controller keeps for one node that has contacted it.
_Avoid_: client, device, peer, host

**Node ID**:
The 10-hex-character ZeroTier identity of a member; the `memberID` path segment in the API.
_Avoid_: member ID, device ID, address

**Authorized**:
The member's `config.authorized` flag: whether the controller admits that node to the network.
_Avoid_: approved, enabled, active, whitelisted, registered

**Authorize / Deauthorize**:
Set `authorized` to true / false while keeping the member record.
_Avoid_: add/remove, enable/disable, approve/revoke, block/unblock

**API token**:
The 32-or-more-character ZeroTier Central credential sent as `Authorization: token <value>`, unrecoverable once created.
_Avoid_: key, password, secret, API key
