* [x] The app complies with the [inclusion criteria](https://f-droid.org/docs/Inclusion_Policy/?title=Inclusion_Policy).
* [x] The app is not already [listed](https://gitlab.com/search?scope=issues&group_id=28397) in the repo or issue tracker.
* [x] The app has not already [been requested](https://gitlab.com/search?scope=issues&project_id=2167965)
* [x] The upstream app source code repo contains the app metadata _(summary/description/images/changelog/etc)_ in a [Fastlane](https://gitlab.com/snippets/1895688) or [Triple-T](https://gitlab.com/snippets/1901490) folder structure
* [x] The original app author has been notified, and does not oppose the inclusion.
* [ ] Optionally [donated](https://f-droid.org/donate/) to support the maintenance of this app in F-Droid.

#### APPLICATION ID: mv.nis.zerotier.manager

```yaml
Categories:
 - Connectivity
License: GPL-3.0-or-later

AuthorName: Ibrahim Hussain
AuthorWebSite: https://github.com/ibrahimhuycn

WebSite: https://github.com/ibrahimhuycn/zerotier-manager
SourceCode: https://github.com/ibrahimhuycn/zerotier-manager
IssueTracker: https://github.com/ibrahimhuycn/zerotier-manager/issues

AutoName: ZeroTier Manager

RepoType: git
Repo: https://github.com/ibrahimhuycn/zerotier-manager.git
```

Why do you want this app added to F-Droid:

> F-Droid has no client for ZeroTier network administration. The official
> ZeroTier app is not here, and flipping a member's authorization from a phone
> otherwise means the proprietary web console. This app does one job: it sets a
> single field (`authorized`) with one write, over three reads — the network list,
> a network's members, and the account status used for the confirmation message.
> No trackers, no proprietary dependencies, no Play Services, and small enough to
> audit in an afternoon.

Summary:

> Toggle a ZeroTier member's authorization

Description:

> Unofficial client for the ZeroTier Central API. It lists the networks an API
> token can see, lists a network's members, and flips one member's "authorized"
> flag on or off.
>
> * Collapsible network sidebar with authorized/total counts
> * Member list with node ID, IP assignments, client version and last seen
> * Copy any IP address with one tap
> * Sort by name, IP address or last seen; search by name or node ID
> * The switch only moves after the server confirms the change
>
> The API token is proven with GET /network before being stored, then sealed by
> the Android Keystore. The UI sits behind the device's fingerprint or screen
> lock on launch and whenever the app leaves the foreground, and FLAG_SECURE
> keeps members out of the task switcher and screenshots.
>
> Requires a ZeroTier account and an API token from ZeroTier Central
> (NonFreeNet). A self-hosted controller exposes a different API and is not
> supported. Not affiliated with, endorsed by, or sponsored by ZeroTier, Inc.
