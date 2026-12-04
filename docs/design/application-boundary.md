# Application and host boundary

The [reference application](reference-application.md) is a public asset catalog
with two uploaders and distinct references for `scene` and `preview`. Its
[installed composition](reference-application.md#transfer-and-verified-read-composition)
uses the real catalog and a controlled HTTP peer. The [product design](ic-blob-storage-design.md)
owns provider acceptance and lifecycle requirements.

## Callers and placement

For the standalone journey, application canister A owns its catalog and is the
configured Blob application authority; separate host B owns Blob state. The browser
authenticates as uploader U. Inter-canister forwarding presents A, not U, to B;
the application must authorize the exact principal U will use directly at B.
User/session mapping stays with A. See [IC caller identity](https://docs.internetcomputer.org/concepts/principals/).

A calls the existing `blob_query` from an update to obtain a replicated observation.
The [IC specification](https://docs.internetcomputer.org/references/ic-interface-spec/)
permits update-context inter-canister calls to ordinary query methods. No additional
inspection endpoint or composite query is needed. B still captures A as caller;
the originating browser's identity is not forwarded. The response describes B's
state at execution, not a lock across A's later callback or catalog mutation.

| Call | Captured caller at destination | Responsibility |
| --- | --- | --- |
| Browser asks A to create/cancel/publish an asset | U at A | A checks its user/asset policy and immutable draft identity |
| A authorizes, inspects objects/references, retains or releases at B | A at B | Blob checks its configured application authority |
| Browser obtains upload authority or inspects its upload at B | U at B | Blob checks the uploader bound to the grant; no reference-management rights |
| Browser transfers/reads file bytes | Selected provider protocol | Minimal owned client handles transfer; original declaration anchors read verification |

Do not proxy certificate acquisition through A and insert U into a caller field.
Neither a DTO, controller status nor Canic membership supplies an application role.
For embedded placement, the application's checked policy path calls the same
library locally. Its public uploader endpoint still captures U independently.
The Canic adapter supplies that host boundary; it gains no separate policy engine.

The current Rust model accepts trusted caller/clock arguments for local use. Those
arguments must never become client-selected fields in exported endpoints. Blob's
own transport needs bounded decoding before allocation and a deliberate reply
budget; the model's slice/work limits do not qualify an RPC decoder.

## Canic adapter handoff

The composition witness embeds Blob in one application canister alongside its
small asset catalog. Canic's adapter is implemented. Fleet-managed creation and
maintenance remain open. This exercises the local composition
boundary; the existing two-canister reference app remains the standalone witness.
It does not place Blob in Fleet's management engine or make provider support a
property of Canic. The adapter and installed witness belong in Canic; this repo
continues to export the same library and standalone host.
[Fleet integration evidence](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/application-boundary.md#fleet-integration-handoff--2026-11-16)

The current experimental supplier surface supports that local witness:

| Adapter responsibility | Existing Blob surface | Required composition |
| --- | --- | --- |
| Allocate durable control state | `local::persistence::{STORAGE_AUTHORITY, STORAGE_KEY}` | Declare `blob.control.v1` in the host’s single Storage bootstrap and pass its exclusive `RuntimeMemory` lease |
| Fresh installation | `Service::create(lease, installation, Installation)` | Bind the actual child principal; use that principal as application authority for checked local catalog operations, with an explicitly configured manager |
| Reopen | `Service::open(lease, installation)` | Load the original record under the same child identity; trap on failure, never fall back to `create` or replace configuration |
| Domain mutation | `Service::execute(caller, Command, now)` | Capture IC time and uploader identity; use the internal application-authority path only after the application's own policy check |
| Read domain state | `Service::inspect(caller, Inspection)` | Preserve upload/reference inspection permissions; a public query never receives application authority merely because it runs inside the child |
| Maintenance | `Service::inspect_management(caller)` and `Service::is_drained()` | Preserve Blob's exact drain/activation attempt and configured manager; combine its readiness with the catalog and actual runtime-call draining |

Use `ic_blob_storage::protocol` for `Command`, `Inspection`, `Installation`,
`Outcome` and `Observation`. The transport budget is
`ic_blob_storage_wire::RPC_LIMITS`. Do not copy DTOs, add a Blob
adapter crate here, or depend on the standalone canister executable. Align shared
Storage/Platform type identities in the actual Canic build; a matching type name
or this table is not compilation evidence. The current record remains bounded to
64 historical uploads/references, with declared-byte accounting and no settlement.

For an embedded catalog, distinguish two paths explicitly. A public uploader
operation passes the captured ingress principal to Blob unchanged. An application
operation first checks the real user's catalog permission, then calls Blob locally
as the configured application authority. Never rewrite every ingress caller to
the child principal or accept an authority principal from request data. Controller
or Canic membership alone grants neither role. Do not make a self-canister call
to reach `Service`; it would add an await and lose local transaction composition.

Validate catalog conflicts and capacity before mutating Blob. A synchronous catalog
and reference update can commit in one IC message, provided subsequent persistence
or reply-encoding failures trap so both stores roll back. An ordinary Rust error
after the first mutation does not roll it back. Keep provider awaits outside this
local transaction and preserve their separate durable obligations when implemented.

Mount only exports with real callers through Canic's Platform/Wire composition.
Endpoint generation must not bootstrap storage, install timers, select a manager
or activate Blob. The child owns one init/pre/post-upgrade sequence. An ordinary
upgrade reopens both owners and leaves Blob drained until the current attempt is
explicitly activated; Canic readiness cannot substitute for that service decision.

The first installed Canic witness must demonstrate two users sharing an object,
refusal of cross-user and forged application authority, atomic catalog/reference
failure, release without harming the other reference, and stop/drain/upgrade/reopen
with both owners preserved. Include malformed endpoint admission and stale
activation refusal through the actual adapter. Reuse supplier unit evidence for
unchanged algorithms; qualify composition itself in Canic. The provider journey
and D3 completion still depend on D0 and an actual integrated transfer/read path.

## Application decisions across delayed replies

A owns one bounded draft record per attempted asset use: the original authorization,
asset name, uploader and first reference, its publication/cancellation decision,
and any unresolved authorization or release. These are application coordination
facts, not another Blob liveness/accounting ledger. Reserve their cleanup capacity
before dispatch. Keep retired identities until an eventual qualified stale-request
rule permits compaction; no TTL-only eviction or generic receipt framework.

1. Persist the exact draft before asking Blob to authorize it. Retry that same
   authorization after an uncertain reply; never allocate a fresh ID as recovery.
   A definitive rejection before admission differs from a missing/uncertain reply.
2. For publication, require the original declaration and exact draft/reference.
   Use an authenticated current Blob observation, not browser-supplied liveness.
   After any await, re-read the draft and asset binding before the local catalog
   commit. Cancellation permanently prevents publication of that draft.
3. All releases go through A's same draft/catalog policy. Record cancellation, or
   remove the exact matching catalog binding and record its release obligation,
   before dispatching a remote release. A late liveness response cannot undo this.
   Keep the reference retained while published; a diagnostic observation alone
   does not lock it against concurrent release.
4. Finish cleanup only after the exact known reference is released/retired, or its
   authorization is conclusively expired without admission; neither case may leave
   unresolved authorization that can create it later. `UnknownReference` alone is not
   completion. Resolve/replay the original authorization, then release that same
   first reference; replay may create an otherwise absent reservation solely to
   retire it. Never request upload authority during this recovery. If authorization
   remains uncertain, keep the draft unpublished with cleanup pending.

The experimental host's exact `Authorize` returns retained IDs before checking
expiry. Its typed `Expired` refusal therefore means the ID was never admitted and
the deadline has passed at Blob. That one result permits completion without a
release. Immutable saved input and [monotonic canister time](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#system-time)
prevent later admission of the same request. An admitted grant must still be
released, even after its deadline. Neither the app's clock nor an expiry error from
another operation supplies this proof. This depends on the supported state-preserving
lifecycle; reinstall/restore and incompatible replacement code are outside it.

During the service's [upgrade drain](ic-blob-storage-design.md#admission-while-draining-and-reopening),
existing-reference cleanup and historical replay remain permitted when state is
valid. A replay that would create a previously absent grant is new admission and
must wait. Keep that draft cancelled with cleanup pending; do not allocate new IDs
or treat a maintenance refusal as proof that authorization never happened.

The remote removal order deliberately differs from the synchronous heap example:
catalog removal and Blob release cannot be one cross-canister transaction. A failed
release may leave excess retention, but must not leave a published asset whose
reference A has already released. IC responses execute separately and other messages
can interleave; see [message execution](https://docs.internetcomputer.org/references/message-execution-properties/).
Embedded composition can be atomic only when both actual stores share the message's
rollback semantics; ordinary Rust errors must still precede mutations.

The cooperating example verifies reads before publication. A browser saying that
verification passed is not proof to A that it read those bytes. The initial reference
application may accept an authorized uploader's publication decision, explicitly as
application policy. A production application requiring independent verification
must select its trusted verifier before claiming that stronger publication rule.
Blob stores no global Verified flag, and publication supplies no access secrecy.

The local catalog stores reference IDs only. Application-authorized reference
inspection returns their bound roots and current local status, including after
cleanup; the example resolves both published assets through that owner. This does
not make a prior Live observation safe to publish after an await or permit an
uploader to inspect application-wide references.

## Provider-facing identity gate

The SDK requests a certificate by root. A delayed request for a cancelled
grant carries no upload ID that could distinguish it from a later grant for
the same root. Blob therefore reserves each admitted root for its original
upload permanently, including after cancellation or expiry. Matching uses of
an Open object acquire references without another issuance right.

The [embedding adapter](../../crates/ic-blob-storage/README.md#embedding-the-caffeine-upload-update)
resolves that original grant and checks the captured uploader, state and
deadline during registration. Final release cannot retract an issued
certificate. Provider scope, proof recovery and charge closure remain open.

## Evidence and acceptance

The [signed standalone tests](../../qualification/ic-blob-storage-tests/tests/signed.rs)
exercise the real host through a PocketIC gateway. Distinct signers cover the
application, manager and two uploaders. A lost registration reply can be inspected
by its original upload ID. A repeat registration refuses. The
[reference-app qualification](reference-application.md#evidence) covers actual
inter-canister caller capture, cancellation across awaits, bounded cleanup and
same-format upgrades.

The [legacy certificate resolver](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage/src/ops/service/uploads/certificate/mod.rs)
established the order of checks: resolve the root’s original grant, then check
its bound uploader. The [publication helper](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/clients/browser/publication.js)
bound publication to the original input and rechecked cancellation after waits.
The [lifecycle regression](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/qualification/ic-blob-storage-pocketic-tests/tests/standalone_lifecycle/mod.rs)
required rejected replacement settings to preserve obligations. The rewrite
implements these checks through one immutable draft, the service’s retained
grant, and installation-bound reopening. Its expiry result follows the current
authorization lookup order. [Earlier comparison and regression details](https://github.com/dragginzgame/ic-blob-storage/blob/0fcf45b52df9ca8af44a31df5e27f0b5f1979bb4/docs/design/application-boundary.md#evidence-and-acceptance)
