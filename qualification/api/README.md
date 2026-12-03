# Callable Wire methods

Run `make check-callable-api` to rebuild the standalone and reference-app release
Wasms and compare them with [the reviewed baseline](callable/). The two text
files record callable names and modes from the Wasms. Each callable must also
match exactly one mounted Wire contract by name and mode. The per-method JSON
files record Wire's routing ID, request and reply roots, reachable schemas and
payload budgets. A shape change can therefore fail CI even when the Wasm export
inventory stays identical.

The text inventory dates from v0.107.1. The first schema baseline uses the
v0.108.0 product declarations with Wire 0.27.1. For an intended API change,
inspect the candidate directory printed by the shared comparison runner, review
the affected manifests against the mount and copy the accepted files into the
baseline. The installed endpoint suite also checks request and reply bytes
captured with the 0.107.1 codecs and verifies that the sparse endpoint refuses
the old positional request.

## How qualification obtains the schemas

The [qualification build script](../ic-blob-storage-tests/build/contracts/mod.rs)
reads the Platform mounts, their Wire codec IDs and budgets, and the Serde
declarations used by their handlers. It preserves field order, variant order
and Serde attributes for `WireSchema`, which describes the fixed Serde body.
It also compares the generated Blob declarations with the reviewed
[packaged schema snapshot](../../crates/ic-blob-storage-wire/src/schemas.rs).
When the fixed bodies change, the qualifier prints the generated candidate path
for review and replacement. The [exporter](../ic-blob-storage-tests/examples/callable-api/main.rs)
uses the packaged inspection API for Blob contracts and nested Blob field
schemas. It registers each schema under a sparse Wire `Message` root and uses
Wire's validated registry and format-1 manifest writer. Wire budgets in
these files exclude the frame header. The native allocation budget is outside
Wire's manifest format.

The packaged schemas use Wire's reference names for their Rust type paths.
When qualification switched to the packaged schemas, all eight resolved method
schemas and both Wasm export inventories matched the previous baseline.

The Wire 0.31.1 baseline adds the `fixed: true` annotations to the existing
ordinary Serde layouts. Removing those annotations reproduces the previous
eight manifests byte for byte.

Wire 0.34 supplies ordinary scalar, container and Platform principal
projections. Method IDs, payload limits and body layouts carry forward from
Wire 0.32.0. Four integer types used by these mounts still lack a native
`Wire` implementation. The [supplier projections](../../crates/ic-blob-storage-wire/src/projection.rs)
cover their existing binary Serde representations.

| Rust type | Encoded unsigned width | Range accepted on the release Wasm |
|---|---:|---|
| `NonZeroU128` | 128 | 1 through `u128::MAX` |
| `NonZeroU64` | 64 | 1 through `u64::MAX` |
| `usize` | 64 | 0 through `u32::MAX` |
| `NonZeroUsize` | 64 | 1 through `u32::MAX` |

Native consumers can enable `ic-blob-storage-wire/inspection` and register the
public `Schema<T>` wrapper for each protocol type.
The two product Wasms have eight callable Wire methods. IC lifecycle hooks have
no callable names. The Caffeine callback and enrollment probes are private
qualification canisters.
