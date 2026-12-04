# Stable storage

The standalone host and embedded applications use the published ic-storage 0.80.0 V1 named allocation directory and Storage-owned Cell format. The host declares all names in one Storage runtime, bootstraps their authorities and passes each exclusive memory lease to its owner. An embedded application can keep its own catalog in a separate lease and call Blob locally. [Supplier release](https://github.com/dragginzgame/ic-storage/tree/v0.80.0)

| Owner | Stable key | Postcard payload limit |
| --- | --- | --- |
| Blob service | `blob.control.v1` | 64 KiB for configuration, maintenance attempt, up to 64 lifetime uploads and 64 lifetime references |
| Callback qualification | `blob.callbacks.v1` | 16 KiB for the gateway binding and acknowledgment history |
| Reference app | `catalog.control.v1` | 64 KiB for configuration and 16 lifetime drafts |
| Enrollment qualification | `enrollment.control.v1` | 16 KiB for the original intent, attempt and outcome |

Each owner writes one bounded Postcard payload to a governed stable cell. Reopening checks the cell envelope and declared length before allocating the payload, then validates the record and installation binding. Blob reconstructs reference counts, indexes and declared-byte usage from the retained records. The finite history limit makes rewriting and validating the complete record practical. Final release preserves historical identities and unresolved exposure.

The control, callback and catalog records use separate Postcard v1 prefixes
(`blob-control`, `blob-callbacks` and `blob-catalog`, each followed by byte `0x01`).
Each reader checks the cell byte cap before loading the payload and then checks
the prefix before decoding. Decoding requires complete consumption and enforces
the collection limits. The private enrollment probe retains its own record format.

Use fresh backing for the new Blob control format. An ordinary upgrade refuses
untagged Postcard records from 0.116.0 and 0.116.1 and earlier Wire records,
including historical Wire v1. Preserve those installations with their original
artifacts and backing.

The callback and catalog cutovers also require fresh backing. Their readers
refuse the unprefixed Postcard v3 records written through 0.117.0. Keep retained
acknowledgments and catalogs with their original backing and artifacts.

## Installation and upgrade

Use `make build-host` or `make build-reference-app`. The selected Cargo Wasm artifact is installable directly.

1. Fresh installation requires empty physical backing and creates each cell in an empty lease.
   Use a fresh canister for a new installation.
2. Drain admission and finish outstanding runtime calls. Stop the canister and issue an ordinary upgrade with the source hook enabled. The CLI signs `Upgrade(None)`.
3. Before constructing Storage, the target requires existing stable pages. Load the original cells, validate the expected installation and preserve the drained maintenance attempt. Start the host, inspect its state and explicitly activate the current attempt.

Storage 0.80 refuses to reopen the Storage 0.78 directory used by Blob 0.110.0.
Retain existing installations on their original code and backing pending a
separately qualified migration. Blob has no export/import runner for this layout
change. Missing cells and malformed records also fail reopening.

The 0.103.3 stable layout and 0.104.0 OP heap still require separate disposition.
The consumed live enrollment probe remains under [Storage #1](https://github.com/dragginzgame/ic-storage/issues/1).
See the [historical OP contract](native-storage.md).

## Qualification

`make test-standalone` exercises ordinary upgrades with live and released
references. Its default run skips both incompatible-predecessor tests. To run
one, build the replacement and prepare the simulator from the repository root.
Select the predecessor from its exact tag and lockfile. For 0.104.0 use the
[prepared OP artifact](native-storage.md#artifact-preparation).

```bash
make install-test-server build-host
export BLOB_TEST_SERVER="$PWD/.tools/blob-test-server"
BLOB_WASM=$(jq -ser '[.[] | select(.reason == "compiler-artifact" and .target.name == "ic_blob_storage_canister") | .filenames[] | select(endswith(".wasm"))] | if length == 1 then .[0] else error("expected one host Wasm") end' target/blob-wasm-artifacts.jsonl)
export BLOB_WASM
```

For the 0.116.0 stable predecessor, substitute its reviewed Wasm path and run
the named refusal test. For 0.110.0 also set
`BLOB_INCOMPATIBLE_STABLE_WASM_POSITIONAL=1` on that invocation. Leave that
variable unset for 0.116.0.

```bash
BLOB_INCOMPATIBLE_STABLE_WASM=/path/to/0.116.0-host.wasm \
  cargo test --locked --manifest-path qualification/Cargo.toml \
  -p ic-blob-storage-tests --test standalone \
  populated_stable_source_survives_refused_directory_upgrade -- --ignored --exact
```

For the 0.104.0 OP predecessor, use its separate test.

```bash
BLOB_OP_WASM=/path/to/prepared-0.104.0-host.wasm \
  cargo test --locked --manifest-path qualification/Cargo.toml \
  -p ic-blob-storage-tests --test standalone \
  populated_op_source_survives_refused_stable_upgrade -- --ignored --exact
```

Require one passing named test. Each test populates and drains a disposable
instance, attempts the incompatible upgrade, then checks the original module
hash, stable bytes, maintenance attempt and outstanding exposure.

Retained tagged refusal logs cover the 0.110.0 → 0.111.0 directory transition
(`target/01110-release/exact-tag-refusal.log`), 0.115.0 → 0.116.0 host and
app (`target/01160-release/old-{host,app}-refusal.log`), 0.116.0 → 0.117.0
control record (`target/01170-release/old-host-refusal.log`) and 0.117.0 →
0.118.0 catalog (`target/01180-release/tagged-app-refusal.log`).

`make test-capacity` exercises distinct, shared and reserved objects at full history. [Standalone measurements](standalone-capacity.md)

The bounded control record and lifecycle guard originated in Blob's
[0.103.3 implementation](https://github.com/dragginzgame/ic-blob-storage/tree/v0.103.3/crates/ic-blob-storage/src/local/persistence).
Later formats retained the bounded record and reopen checks while changing the encoding. Closed admission and retention of obligations across upgrades also follow
the [legacy lifecycle regression](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/qualification/ic-blob-storage-pocketic-tests/tests/standalone_lifecycle/mod.rs).
