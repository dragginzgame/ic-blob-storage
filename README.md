# IC Blob Storage

IC Blob Storage helps Internet Computer applications control who can upload
large files, verify the bytes they read, and track which application assets still
use each object. The application owns its users and catalog. Blob owns upload
grants, object references, and declared-byte accounting.

**Status.** The Rust library and standalone host are experimental. The current
release supports local integration and same-layout upgrades. Live Caffeine
admission and billing closure remain unqualified, and the API and persistence
format are still subject to change.

[Application contract](docs/design/application-boundary.md#callers-and-placement)
· [Run the local walkthrough](#get-started-locally)

## What does Blob do?

- **Authorize uploads.** An application reserves an upload for a specific
  uploader, object declaration, and deadline. Only that uploader can register
  it. Each root has one upload lifetime.
- **Verify reads.** The Rust library can verify a streamed Caffeine-format read
  against the original root, byte length, and metadata. The application decides
  when to publish a catalog entry.
- **Track shared objects.** Multiple assets can hold separate references to the
  same object. Releasing one leaves other references usable. Blob keeps
  tracking unresolved declared-byte exposure after final release.
- **Keep control records across upgrades.** The standalone host stores bounded
  grants, references, and accounting in a named IC Storage allocation. Its
  capacity includes historical identities. Check the layout before upgrading
  an existing installation. [Stable storage contract](docs/design/stable-storage.md)

## When is it useful?

Use Blob when users upload assets such as images, audio, or 3D models and the
application needs uploader permissions, integrity checks, declared-byte limits,
or shared references. The canister keeps the control records. The transfer
client handles file bytes separately and requires an existing authenticated
proof and a caller-owned durable claim before sending PUTs.
[Browser transfer client](clients/browser/README.md)

## Get started locally

From the repository root, with Rust 1.100.0 and Make installed, run:

```sh
make example-local
```

The walkthrough uses two synthetic uploaders and an in-memory catalog. It shows
two assets sharing an object, rejects a corrupt read, and releases the final
reference while keeping unresolved usage visible. It runs without a canister,
provider account, certificate, or live transfer.
[Walkthrough source](crates/ic-blob-storage/examples/local_asset/main.rs)

## Where can I read more?

| Package | Role |
| --- | --- |
| [`ic-blob-storage`](crates/ic-blob-storage/README.md) | Rust service, read verification, and embedding interface |
| [`ic-blob-storage-wire`](crates/ic-blob-storage-wire/README.md) | Typed RPC contracts and schema inspection |
| [`ic-blob-storage-canister`](crates/ic-blob-storage-canister/README.md) | Experimental standalone Wasm host |
| [`ic-blob-storage-reference-app`](crates/ic-blob-storage-reference-app/README.md) | Example application with durable drafts and a catalog |
| [`ic-blob-storage-cli`](crates/ic-blob-storage-cli/README.md) | The `blob` command for inspection, offline preparation, and guarded maintenance |

- For an installed local flow with the real application and Blob Wasm, see the
  [reference application guide](docs/design/reference-application.md#run-and-install).
- For the service model and operator commands, see the
  [Blob design](docs/design/ic-blob-storage-design.md),
  [storage inspection guide](docs/operations/storage-inspection.md), and
  [standalone maintenance runbook](docs/operations/standalone-maintenance.md).
- For current qualification, operational limits, and next steps, see the
  [current status](docs/status/current.md), the
  [CI guide](docs/operations/continuous-integration.md), and the
  [changelog](CHANGELOG.md).
- For provider observations, recovery research, and open acceptance criteria,
  see the [Caffeine design and qualification history](docs/design/caffeine-contract-review.md).
- The rewrite has no automatic migration for legacy installations. The previous
  implementation retains its own recovery obligations and historical evidence.
  [Legacy repository](https://github.com/dragginzgame/ic-blob-storage-legacy)
