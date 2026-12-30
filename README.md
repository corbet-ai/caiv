# caiv

<!-- ccid:security:begin (rendered by ccid render; do not edit by hand) -->
**Security and dependencies:** watched by Renovate (with OSV vulnerability alerts); an update is merged only when its tests pass. See the [security policy](SECURITY.md).
<!-- ccid:security:end -->

`caiv` is the letter `v` (Vendors) of the `cai` family: the vendor declarations of
that family, their loaders, and the argv-template rules.

A vendor declaration (`vendors/<vendor>.toml`; the file stem is the vendor name) holds
`[[access]]` methods — how a tool reaches the vendor, with harness, path letter and
meter floors — and `[[models]]` — the models the vendor serves, with maker, context
size, what they read besides text (`inputs`), the name the public lists have for them
(`listed_as`, by which a price is found), pricing, floors, and the access methods that
serve them, the one to prefer first. A command stands at an access only where the
harness card (`caih`) holds no launch for it; what starts a model is written once.
A declared price is a finite number, zero or more. In an argv template
braces around a placeholder do not hide it: `{{brief}}` is refused like `{brief}`.
This crate parses and validates those declarations and knows nothing of
accounts, profiles, or offers: kind and tier are requested by tools, never a model
name, and live outside this crate.
The meter kinds of a floor are
[`caio`](https://git.corbet.ch/corbet-ai/caio)'s `MeterKind`, re-exported as
`caiv::MeterKind`.

The nine vendor declarations of this repository live in `vendors/` and are compiled in:
`caiv::built_in_vendors`. `caiv::load_vendors` reads another folder of such files.

`caiv check` owns these files and refuses every field it does not know. The library
passes over an added field with a notice naming the file; a field about zones, prices
or rights (`off` and `serves` among them), at any depth, it refuses too. `schema = 1`
(or nothing) at the top of a file; a higher number says a field changed its meaning
and is refused.

## Command

Read-only; `default-features = false` leaves it out of a library build.

```sh
caiv check --vendors vendors [--json]
caiv list --vendors vendors [--json]
```

Exit status `0`, `1` when a declaration is invalid, `2` on a usage or file error.

## Releases

Releases are declared in `.ci/release.toml` and cut on demand through `cidr`, as a
forge-only library release `v<version>` (the crate archive `caiv-<version>.crate`,
no external registry).
