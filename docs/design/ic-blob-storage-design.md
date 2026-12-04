# IC Blob Storage design

Product scope and ownership are accepted. API, persistence and provider
contracts remain experimental. See the [current handoff](../status/current.md)
for the release, active work and live custody.

## 1. Product direction

`ic-blob-storage` lets an Internet Computer application authorize large-file
uploads to Caffeine, keep track of the files it uses, and understand outstanding
storage obligations. File bytes travel directly between clients and Caffeine.
Blob keeps the small amount of durable control state needed to manage them.

The maintainer has confirmed two requirements: **Caffeine first**, and **usable
both independently and with Canic**. The rewrite exists because the predecessor
grew beyond an understandable product scope. Its reported roughly 100,000 lines
are motivation, not a measured baseline or a feature-parity target.

The accepted direction is one service library with explicit hosting boundaries, one
working upload/read/reference journey, and incremental qualification. Standalone
use must be a first-class maintained path. Canic adds deployment and composition;
it must not supply missing Blob business logic.

Sections 1–4 retain the accepted product scope and ownership. Sections 5–8 specify
the selected rules, subject to D0 provider feasibility. The explicit experimental
profiles and §12 distinguish current behavior from those intended guarantees.
This document does not adopt old APIs, formats, deployments or recovery obligations.

## 2. First useful journey

Start with one application, one Caffeine namespace/account binding, and at least
two authenticated uploaders. Propose public application assets for the first
example: an image or model uploaded by an authorized user. Here, **publication
means publication in the application's catalog**, not making provider bytes
accessible for the first time. Caffeine's [delivery documentation](https://help.caffeine.ai/hc/en-us/articles/46899784111380-File-Storage-Troubleshooting)
describes access by possession of the complete URL. Delaying catalog publication
does not provide confidentiality. Private serving remains outside this release.

1. The developer builds and installs a small standalone Blob canister without
   Canic. Configuration names the application authority, provider binding and
   finite resource limits. Provider account setup is explicit.
2. The application authorizes a particular uploader to store a particular file,
   within an expiry and quota. The service reserves capacity before granting
   externally usable upload authority.
3. The client obtains that authority and uploads directly through the selected
   Caffeine SDK. Interrupted work retains its original upload identity.
4. The client reads the file back and verifies content identity and length against
   its trusted original declaration. The application decides whether to publish
   its asset record.
5. A second asset can hold a distinct reference to the same registered object
   within that application. Releasing the first reference preserves the second.
6. The application releases the final reference. Inspection distinguishes local
   release from provider deletion and billing settlement.
7. A qualified ordinary upgrade preserves references, reservations and unresolved
   effects. Lost replies can be inspected without creating a fresh operation.

Then run the same application journey in a Canic-managed host using the same
library. A dedicated standalone service deployed by Canic is also useful; it
does not require embedding Blob into every application canister. Qualify each
arrangement actually offered rather than assuming one proves the other.

The first delivery includes runnable instructions and a small client example.
Use one representative multi-chunk file as well as a small file. No fixed size,
throughput, price or confidentiality promise is chosen before measurement and
provider review.

### D0 first gate: supported independent Caffeine access

The candidate is an independently installed Rust host using Caffeine storage.
The November rewrite probe tested the published payer/owner recipe. Toko
staging selected project self-funding and reached a missing-account
403 at tree admission. The [current handoff](../status/current.md) separates the
staging investigation from the consumed rewrite probe. General provider guarantees remain open.

| Contract question | Required answer/evidence | Current disposition |
| --- | --- | --- |
| Independent access | Published independent Rust integration and qualified fresh enrollment | Published recipe and acknowledged fresh payer funding; owner binding, allocation and gateway admission still to qualify |
| Account and namespace | Actual payer, namespace binding and exclusive retention/deletion scope | Require one immutable binding and exclusive scope; provider support unqualified |
| Upload authority | Exact enforced fields, caller/bearer semantics, validity and in-progress transfer rules | Reviewed path uses an IC-certified method/root reply; provider enforcement remains unqualified |
| Lost authority reply | Recovery of the original usable proof, or explicit blocked outcome | Legacy retains original IC request identity; recovered-proof acceptance and SDK resume remain unqualified; no second issuance fallback |
| Object identity and callbacks | Deletion scope/key, incarnation support, authenticated message source and exact meaning | Unqualified; unknown objects cannot grant deletion |
| Authority lifetime | How old or delayed authority becomes incapable of recreating storage/charges | Unqualified; no arbitrary grace period |
| Closure | Evidence of deletion and separate final charge cutoff, including late effects | Unqualified; retain unresolved Closing objects |
| Charging and limits | Upload, storage and download charges; behavior after balance exhaustion; enforceable caps, if any | Account-specific evidence required; prefunding is not a liability cap |

D0 requires evidence of host enrollment, account and namespace binding, usable
authority, direct transfer and retention semantics. D1 exercises installed local
behavior with controlled peers. Bounded D2 observations can refine D0 while
general guarantees remain open. Use the [field enforcement matrix](caffeine-contract-review.md#field-enforcement-required-before-registration)
to identify the missing witness. Live operations remain subject to the
[repository authority and custody rules](../../AGENTS.md#scope).

## 3. Scope and exclusions

| Responsibility | Initial disposition |
| --- | --- |
| Upload authorization and bounded admission | Essential Blob behavior |
| Durable upload identity, registration and references | Essential Blob behavior |
| Caffeine upload authority and required callbacks | One concrete integration, qualified against the selected provider contract |
| Direct upload and verified read | One owned minimal transfer client; application owns publication after verified read |
| Logical usage and outstanding provider exposure | Essential, with explicitly different meanings |
| Inspection, lost replies and ordinary upgrades | Part of the useful journey, not a later reliability rewrite |
| Canic hosting | Thin consumer-owned composition over the same library |
| Private serving, encryption and revocable download access | Deferred pending a named consumer and provider capability |
| Automatic funding, tenant balances, invoicing and refunds | Deferred; begin with explicit operator-provisioned funding |
| Multiple providers or storing file bodies in canisters | Out of the initial product |
| Cross-tenant deduplication, global content catalog and sharding | Deferred; no speculative abstraction |
| Bulk publication CLI, browser automation and worker bridge | Deferred until the small client journey demonstrates a need |
| Arbitrary backup rollback and cross-schema migration framework | Out of the first supported recovery contract |
| Legacy compatibility, live probes and retirement work | Separate legacy-owned scope; never imported into this checkout |

Deferring funding automation does not make storage free. The first service must
know which provider account can incur charges and expose unresolved obligations.
If that provider arrangement cannot operate without a Blob-owned paid call, admit
that single funding operation explicitly before the first live journey; do not
hide it in installation or introduce a general payments subsystem.

## 4. Architecture and ownership

```mermaid
flowchart TD
    App[Application policy and asset catalog] --> Client[Small Blob client]
    Client --> Standalone[Standalone Blob host]
    Client --> Canic[Canic-owned host adapter]
    Standalone --> Blob[ic-blob-storage service library]
    Canic --> Blob
    Blob --> Storage[Host-granted IC Storage allocations]
    Blob --> Provider[Caffeine protocol boundary]
    Client -->|File bytes via provider SDK| Caffeine[Caffeine storage]
    Provider --> Caffeine
```

The two hosts are alternative placements of the same state owner, not replicas
of one installation. An application embedding Blob calls the library locally;
a remote caller uses the hosted protocol. Nothing should require a remote call
back into the same canister to reuse a workflow.

An embedded application may compose synchronous reference changes and local
catalog changes within one IC message where both stores support its rollback
semantics. Remote catalog calls and provider effects remain separate transactions.

The [application/host boundary](application-boundary.md) makes the public asset
catalog the first reference consumer. It specifies direct uploader versus
application calls, cancellation while authorization/publication is unresolved,
and catalog removal before remote release. It also identifies the root-only
certificate request's historical grant ambiguity. These are integration rules;
the offline example does not qualify their remote execution.

| Owner | Owns | Does not own |
| --- | --- | --- |
| Application | User identity mapping, permission to create assets, catalog transactions, publication and reference-release coordination | Provider protocol or a second Blob ledger |
| Blob library | Upload policy, reservations, registration, references, usage, provider-operation meaning and durable recovery state | Endpoint exports, framework lifecycle, deployment or application login |
| Standalone host | Actual caller capture, endpoint mounting, transport bounds, initialization and lifecycle composition | Alternate service rules |
| Canic adapter, in Canic | The same host duties within its runtime, memory grants and deployment/funding bindings | A copied Blob engine or implicit user authority |
| Caffeine boundary | Translation of the selected provider contract and authenticated result/callback handling | Invented provider guarantees |
| Client | Local file preparation, serial provider transfer, retained request identity and read verification | Authority to declare provider settlement or mutate the application's catalog |

Use IC Storage checked allocations through one host-owned runtime. Blob declares
its needs and accepts admitted grants; it neither assigns raw memory IDs nor
creates another memory manager. The host owns wakeups if a demonstrated workflow
needs them; Blob owns the durable work being resumed.

### Selected crate layout

The five [product crates](../../Cargo.toml) share a version and lockfile.

| Owner | Responsibility |
| --- | --- |
| `ic-blob-storage` | Service rules, durable records, Caffeine integration and read verification |
| `ic-blob-storage-wire` | RPC contracts, frame codecs and native inspection schemas |
| `ic-blob-storage-canister` | Standalone endpoints, caller capture, Storage bootstrap and lifecycle |
| `ic-blob-storage-cli` | Native inspection, signed-request custody, guarded installs and maintenance |
| `ic-blob-storage-reference-app` | Application drafts, publication decisions and cleanup across calls to the standalone host |
| [Browser client](../../clients/browser/README.md) | Caller-owned transfer claim, serial uploads and verified reads |
| [Qualification workspace](../../qualification/Cargo.toml) | PocketIC suites and installed callback, enrollment and reply probes. Packages have independent unpublished versions and a separate lockfile. |
| [Canic adapter](application-boundary.md#canic-adapter-handoff) | Embeds the library alongside the application catalog. Canic owns the adapter, fleet integration and its composition tests. |

Each host supplies exclusive leases from one Storage bootstrap. Hosts mount endpoints explicitly. Domain tests live with the
service, browser tests with the client. Blob’s standalone build and tests run
independently of Canic. Both Rust workspaces use the installed Toko snapshot.

## 5. Small domain model

### Identities and one object owner

Every actual provider object must resolve to **one local owner of all references
and deletion decisions**. Upload attempts are not independent deletion owners.
Initial installations require exclusive retention authority over their provider
deletion scope. Another installation must not write into that scope. A provider
lease isolating retention could support another model later; it is not assumed.

| Identity | Immutable meaning and ownership |
| --- | --- |
| Installation binding | Actual service, configured application authority, provider/account/namespace and exclusive deletion scope; fixed for the installation |
| Provider object key | Qualified provider binding + deletion key/root + provider incarnation when supported; resolves to exactly one local object owner |
| Upload ID | One application-authorized declaration, uploader, deadline and first reference ID; points to the object owner, never a separate deletion right |
| Reference ID | Application-scoped name bound permanently to one object; application supplies it, including the first reference in upload authorization |
| Operation identity | Exact scoped mutation and arguments; replay cannot change its target or recreate a released reference |

Resolve the provider key and compare declarations before accepting a new upload
identity. A matching authorized use attaches a distinct reference to the same Open
owner and counts no second stored copy. This is application-authorized reference
acquisition, not permission for another provider upload. Before first registration,
the original bound uploader may consume its still-eligible grant; concurrent grants
for the same reserved key are refused. After registration, missing authority requires
qualified recovery of the original IC result, or remains blocked. Another upload ID
cannot obtain fresh issuance. Conflicting declarations reject.
Closing or Settled keys cannot be admitted as new objects in the initial release.
The maintainer selected one upload lifetime per root on 2026-11-14, including
cancelled/expired grants that never registered. Keep the original root claim for
the installation lifetime; a new upload ID, uploader or deadline cannot restart
it. This deliberately prevents retrying cancelled content under the same root.
Additional references to an existing Open owner remain supported. Do not work
around retirement by manufacturing different metadata or resetting the ledger.
If the provider lacks incarnations, do not invent a local generation that its
callbacks cannot distinguish. Record layout may combine records; ownership may not.

The binding cannot be changed to reinterpret existing obligations. A new binding
requires a separate installation/scope and an explicit disposition of the old
one. Dynamic tenant enrollment and cross-tenant sharing remain out of scope.
Reference IDs have one lifetime: reserved for a grant, live on registration or
retain, then released (or retired unused on cancellation). They are never recycled.
Releasing a reserved first reference atomically cancels its unconsumed grant and
frees its byte reservation. If consumption already committed, the same request
performs the normal live-reference release instead; the two transitions serialize.
Unexposed retirement preserves the root claim without adding provider exposure;
it is not a deletion acknowledgment or settlement outcome.

### Permission table

| Operation | Authorized actor | Effect |
| --- | --- | --- |
| Authorize upload | Configured application authority | Bind exact declaration, uploader, first reference ID and deadline; reserve resources |
| Obtain upload authority | Uploader bound to that grant | Consume eligible grant; register before any usable authority can escape |
| Inspect upload | Bound uploader or application authority | Read that upload's state/outcome; no credential reissue implicit in inspection |
| Retain/release reference | Application authority | Manage application-owned uses, not uploader-owned lifetimes |
| Inspect reference | Application authority | Read exact target, historical result and current liveness |
| Inspect known object | Application authority | Read original grant, local retention and live-use count; no provider availability or deletion permission |
| Inspect application-wide usage/obligations | Application authority or explicitly permitted operator | Bounded inspection; no grant or reference mutation |
| Process provider message | Authenticated actor/proof required by selected protocol | Record its exact meaning for a matched original obligation |

Knowledge of any ID/root grants nothing. Controller status and Canic membership
grant no application role. Anonymous callers are not authenticated uploaders.
Only the bound uploader may acquire authority from Blob; whether another holder
can use the resulting proof depends on the provider's bearer/identity contract.

Public endpoints capture actual ingress identity. Embedded code enters through
an explicitly trusted application-policy boundary after its own checks. Neither
path accepts an ordinary DTO field claiming to be an authorized actor. This is
an internal API boundary, not a second identity framework. The application can
always name and release the predetermined first reference if the client disappears.

### Declaration and effect bounds

The accepted root, length, manifest and provider-enforced limits must describe
the same permitted object. The provider contract must fill in the enforcement
column below before the service claims a bound on actual storage exposure.

| Declaration field | Blob validation | Provider fact to qualify |
| --- | --- | --- |
| Binding and object key | Match immutable installation and unique owner | Upload and deletion use the same account/namespace/object identity |
| Root and manifest | Bounded structure, chunk ordering and authenticated root construction under selected algorithm | Which content commitments are actually enforced |
| Length and chunk sizes | Checked totals and root/length relationship, including partial final chunk | Cannot accept more bytes/copies than the admitted bound; tree consistency alone is insufficient |
| Uploader, deadline and first reference | Actor/grant checks and immutable reference target | Identity-bound versus bearer use, expiration and ongoing-transfer behavior |

Reject inconsistent declarations before exposure. A malicious uploader can skip
the example client, so optional download verification is not admission enforcement.
If the provider cannot enforce the required bound, D0 must explicitly choose
weaker **declared usage** semantics or block that profile; it cannot label those
values conservative physical exposure. SDK transfer progress stays client-owned;
Blob persists only bounded control information required by this contract.

## 6. Registration, availability and deletion

Use precise statements instead of one ambiguous `Complete` or `Verified` flag:

| Fact | What it proves |
| --- | --- |
| Reserved | Local capacity was set aside for an exact upload |
| Registered | Upload authority may have escaped; retention intent and a first reference were committed |
| Client verified a read | Those observed bytes matched the expected declaration at that time |
| Referenced | At least one local application use remains |
| Final reference released | The application no longer requests retention through this installation |
| Provider deletion acknowledged | Only the meaning established by the actual provider callback contract |
| Billing settled | Only the independently established charge cutoff/settlement meaning |

Registration and references belong to durable Blob state. Client verification is
an observation, not a server-side proof of permanent availability. There is no
independent verifier service, attestation worker or public "mark uploaded" setter
in the proposed initial design. The application may require verified reads before
publishing and must handle a later unavailable object.

For the reviewed Caffeine path, registration and the method/root reply are one
synchronous host execution. Grant consumption, object binding, first-reference
creation, reservation transfer and possible exposure commit before that reply can
become usable IC-certified authority. There is no provider acquisition request or
completion callback in this transition. Expiry frees only a provably unexposed
reservation; later revocation cannot retract a committed reply or erase exposure.

Distinct references protect overlapping application uses. Acquire the new
reference before publishing a second asset; release the old one only when its
application use has ended. The application retains exact requests across its
catalog transaction and Blob calls. A failed catalog commit can leave a reference
to release; a lost response must not cause the application to invent a new upload.
There is no atomic transaction spanning a remote catalog, Blob and Caffeine;
the local embedded case is described in §4.

### Object transitions and closure

| State | Meaning | Allowed next step |
| --- | --- | --- |
| Open | At least one live application reference; no availability assertion | Authorized additional references, or release; last release atomically enters Closing |
| Closing | No live references; irreversible refusal of new references and new upload-authority exposure | Record original outcomes and resolve outstanding obligations; never reopen |
| Settled | Selected provider contract proves closure, including authority lifetime, deletion and charge cutoff | Inspection and historical replay only; retain callback/replay protection |

A reserved, unexposed grant precedes these object states. Release and synchronous
issuance have two possible orders:

| First committed transition | Later transition and retained obligation |
| --- | --- |
| Release cancels the reserved first reference | The root remains retired; delayed issuance refuses; no provider exposure was created |
| Issuance registers the object and commits its reply | Final release enters Closing and retains exposure, even if the uploader has not received the IC-certified result |

No later grant can replace that root's original lifetime. A grant cannot cancel
or expire away an Open/Closing object's exposure. Refusing another issuance call
does not stop delivery or independent recovery of an already committed IC result.
The original ingress expiry also does not expire that historical result's derived
authority: a later IC read-state certificate can attest the same reply after that
deadline. Keep [grant, ingress, certificate and provider lifetimes distinct](caffeine-contract-review.md#authority-lifetime).

Closing retains every issued, possibly issued or unresolved upload authority.
Before settlement, prove that authority cannot recreate bytes or charges: for
example, qualified revocation, or expiry plus an established bound on in-progress
transfers. A deletion acknowledgment alone is insufficient. Late delivery of the
original certified reply is covered by exposure already recorded at registration;
it causes no new local transition and must not reopen the object. A cooperating
client stops forwarding authority after learning of Closing, but that is not a
provider guarantee. If authority can remain usable, keep Closing with its unresolved
reason and exposure capacity occupied. An arbitrary grace period proves nothing.

| Provider message/fact | Local meaning |
| --- | --- |
| Request for permission to delete | Evaluate matched Closing owner and authority-lifetime rules; response is only permission, not a deletion receipt |
| Permission response sent | Does not prove provider receipt or action |
| Authenticated deletion acknowledgment | Record exactly the provider-defined deletion fact; no implied charge cutoff |
| Authenticated final charge/closure evidence | Settle only when all outstanding authority and effects are also closed |
| Unknown, mismatched or stale object message | Return the protocol's qualified refusal/unknown response; missing state never grants deletion |

Duplicate or delayed messages cannot affect another owner or move Closing/Settled
back to Open. If the protocol cannot express safe refusal or cannot isolate the
deletion scope, that is a D0 incompatibility, not permission to guess a response.

## 7. Bounded state and uncertain operations

### Message boundaries and resumption

Entry authorization and validation precede mutations/effects. Precompute each
local transition, then commit it synchronously with no external await. An ordinary
Rust error after a partial mutation is not rollback. Propagate stable-write traps
for IC message rollback; native tests must not assume transactional memory.
IC atomicity covers a message execution, not the request plus its later callback.
A callback trap cannot undo the earlier commit. See [message execution](https://docs.internetcomputer.org/references/message-execution-properties/).

Before an external mutation, retain exact intent, reserved outcome capacity and
possible dispatch. Distinguish proven not sent, known result and uncertain.
Timeout, malformed reply, absent lookup or a fresh request ID cannot make an
uncertain effect safe to repeat. Enforce the restriction at its object/obligation
owner, not just at its request ID. Only qualified idempotency or proof of no send
permits another attempt.

On resumption: (1) authenticate and correlate the provider outcome to the original
attempt, (2) persist that fact and remaining obligation, (3) read current grant,
reference, readiness and object state, then (4) decide whether any *new* authority
or effect is allowed. Caller revocation cannot suppress recording a real result.
A Closing object never reopens. Commit the outcome before optional follow-on work
that could trap; if outcome persistence itself fails, the original possible-effect
record still prevents redispatch. Unauthenticated input is not outcome evidence.

Lost-authority recovery must recover the original usable proof or report blocked.
A method/hash descriptor or registered row is not that proof. Keep the original
IC request identity; do not rerun the issuance endpoint or allocate a new upload ID
to manufacture a replacement. An equivalent fresh proof would require a separately
reviewed protocol change, not a retry mode in this design. Cooperating clients
respect revocation and Closing, but cannot retract possession or independent
recovery of the original IC result. Provider authority-lifetime rules must prevent
recreation. Claim resumable upload only for the demonstrated SDK path.

The [reviewed Caffeine path](caffeine-contract-review.md#candidate-protocol-what-actually-crosses-the-boundary)
issues the descriptor in a synchronous host update; the client obtains its IC
certificate and transfers bytes. Registration and possible exposure commit before
that reply, with no host-to-provider certificate acquisition await. Apply the
resumption rules above wherever a real asynchronous boundary exists; do not invent
one to fit a generic provider interface.

### Accounting and admission

For an admitted object bound of B bytes, define R as capacity reserved by unexposed
new-object grants, L as bytes counted once for each Open object, and E as bytes
counted once for each object with possible unresolved provider storage exposure.
The E claim requires §5's enforced bound. It includes possibly absent and released
objects; it is neither measured physical storage nor a bill. Outstanding charge
or authority facts remain separately recorded even when a byte measure is zero.

| Event for one 100 MB object | R | L | E | Record-capacity consequence |
| --- | ---: | ---: | ---: | --- |
| New object authorized | 100 MB | 0 | 0 | Reserve object, grant, first reference and all required outcome/cleanup slots |
| Registered with first reference | 0 | 100 MB | 100 MB | Transfer reservations atomically; record possible authority exposure |
| Second reference acquired, including through another upload ID | 0 | 100 MB | 100 MB | Consume reference/outcome slots; reserve its future release capacity |
| First reference released | 0 | 100 MB | 100 MB | Retain released identity/result using reserved capacity |
| Final reference released → Closing | 0 | 0 | 100 MB | Preserve closure/outcome slots; refuse new authority/references |
| All provider obligations demonstrably closed → Settled | 0 | 0 | 0 | Retain replay/callback protection; no implicit identity reuse |
| Unexposed grant expires instead of registering | 0 | 0 | 0 | Release byte reservation; retain its retired identity/result |

The expiry row is an alternative from the first row, not a step after settlement.
These counters overlap; R + L + E is not total storage. Initial admission enforces
R + L against the logical capacity limit and R + E against the exposure capacity
limit, reserving both future uses before registration. Each successful registration
moves B from R to L/E without expanding either sum. References consume record
capacity without another byte charge. Final release frees L, never E; repeated
upload/release cannot bypass the exposure limit. Also bound object count, grants,
manifest work, reference/receipt history and inspection pages. Reject empty files
initially; small inputs must not evade record limits.

Admission reserves the space for every admitted reference's release result and
each possible external outcome. Exhaustion blocks new discretionary work, not
inspection or already admitted cleanup. Late/duplicate messages must use existing
bounded records rather than create unlimited event history.

Caffeine's [consumer billing guide](https://help.caffeine.ai/hc/en-us/articles/49362898986644-File-Storage-Costs)
describes upload, continuing-storage and download charges, including accrued
storage charges after credits run out. That is not proof of this crate's account
terms. D2 must qualify actual charges, download exposure and cutoff; finite
prefunding or finite E does not establish finite monetary liability.

### Replay and retention

The bounded pilot retains upload outcomes, immutable reference targets/released
states and effect evidence for the installation lifetime, with explicit capacity
limits. Exact replays authenticate and return historical outcomes without applying
the mutation again. Changed arguments reject. Replaying a successful retain after
release cannot resurrect it. Inspect current liveness separately.

Use domain records for those outcomes; add separate intent/result storage only
where external evidence needs it. Do not duplicate every operation in a generic
receipt journal. Before D4, select and qualify compaction that preserves permanent
stale-request refusal (for example retired sequence ranges or enforced request
validity windows plus durable retirement). TTL deletion alone is prohibited.
Until that rule exists, no eviction or sustained-use claim is supported.

## 8. Persistence and lifecycle

The [stable storage contract](stable-storage.md) owns the record formats,
allocation limits, fresh-install and reopen checks, and predecessor disposition.
The [0.100.2 installed profile](https://github.com/dragginzgame/ic-blob-storage/blob/0fcf45b52df9ca8af44a31df5e27f0b5f1979bb4/docs/design/ic-blob-storage-design.md#experimental-installed-profile-in-01002)
records the earlier Wire layout and its original qualification.

### Trusted management path

The configured manager controls admission. A controller using the supported
path drains the current attempt, stops the host, installs a reviewed compatible
upgrade and verifies reopening before activation. Use the
[maintenance runbook](../operations/standalone-maintenance.md) for the commands.
Fresh installs use separate [paired inputs and target checks](reference-application.md#check-proposed-targets).

An unrestricted controller can bypass this path. Snapshot load restores code
and memory without running the ordinary post-upgrade hook. A restored ready
flag, module hash or version cannot prove continuity. The supported maintenance
path excludes snapshot restore, reinstall and arbitrary state replacement.
[IC snapshot semantics](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/)

### Admission while draining and reopening

Use one library-owned admission gate, composed by either host. Closing it is a
durable synchronous transition before the manager requests stop. The host
authenticates the configured management path; an uploader, application-authority
request or ordinary request field cannot assert that management authorization.
Do not add independent upload, reference, timer and provider readiness flags.
The experimental durable service implements the local rules; provider-resume and
production management rules remain future work.

| Operation while admission is closed | Selected rule |
| --- | --- |
| Inspect existing validated state | Allow under the ordinary caller policy; inspection grants no authority |
| Exact authorization or retain replay already recorded | Return the historical outcome without creating a record, reference or effect |
| New grant, attachment, reference or registration | Refuse, even if capacity is available; do not consume its IDs |
| Release an admitted reference or expire an unexposed grant | Allow local cleanup; preserve permanent identities and unresolved exposure |
| Record a matched authentic result from an already dispatched operation | Preserve its outcome and obligation; do not chain another call or reopen admission |
| Timer, retry, new deletion permission or other provider dispatch | Refuse new external effects; clearing timer demand alone is insufficient |

These permissions apply only while the platform runs the canister and the accessed
state is valid. A stopped canister serves no application calls. If durable roots
cannot be validated on reopen, expose only safe host diagnostics, not cleanup over
untrusted records. Unknown-reference cleanup still cannot declare completion;
if resolving it requires a new authorization, the application keeps cleanup pending
until admission reopens. Closed admission does not revoke an escaped certificate.

Activation must refer to the **current maintenance attempt**, whose identity is
retained across the upgrade and never reused. A later drain invalidates every
earlier activation request, including a delayed retry after a lost reply. One
current attempt and its disposition suffice; do not add an unbounded maintenance
receipt ledger. Exact activation replay for that attempt may report its prior
outcome, but cannot reactivate a later closed attempt. The manager serializes
management work for the target; activation also requires its verified artifact,
installation binding and successful reopen checks. This is protection within the
trusted path, not a proof against controller bypass or snapshot restoration.

### Interrupted management operations

Each stage binds the signed request to its network, target, artifacts and
maintenance attempt. Dispatch claims that request durably before submission.
Advancing requires the original acknowledgment and a matching current
observation. A stopped canister or matching module hash alone cannot establish
which request ran. A partial claim or forgotten outcome keeps the attempt
unresolved. A delayed activation cannot reopen a later drain.

The [runbook](../operations/standalone-maintenance.md#interruption-decisions)
owns recovery decisions. Its [installed qualification](../operations/standalone-maintenance.md#evidence-and-limits)
covers retained references and unresolved exposure across a compatible upgrade.

For an effect-capable host, outstanding runtime callbacks must drain before
replacement. A required unbounded provider wait is an open lifecycle decision.
A bounded wait can still leave an uncertain outcome and attached-cycle exposure.
[IC management contract](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/)

## 9. Delivery and acceptance

| Increment | Deliverable | Evidence required to move on |
| --- | --- | --- |
| D0: provider feasibility and contracts | Supported independent Rust-host arrangement, named consumer, completed provider table, identity/authority and management policy | Establish supported access first; qualify object/namespace scope, declaration enforcement, authority recovery/lifetime, callback meanings and charge terms before API/persistence freeze; select exact management entrypoint before D1 |
| D1: local standalone slice | Library, governed persistence, small host and one client example | Two uploaders with cross-user refusal; multi-chunk upload/read; corruption rejection; overlapping references; quota exhaustion and cleanup; lost replies; actual canister upgrade and rollback refusal using labelled provider substitutes |
| D2: bounded provider pilot | Same client and host against an explicitly selected live provider installation | Authorized finite funding/objects, actual account charge/cutoff terms without assuming a spending cap; usable authority recovery, transfer and verified read; retained disposition for every object, outstanding certificate and unresolved cost |
| D3: Canic composition | Canic-owned adapter and runnable application | Same journey and permissions, one memory/lifecycle owner, preserved application and Blob state on upgrade; independent standalone path still works |
| D4: sustained-use claim | Measured capacity, maintenance and operator procedures | Workload-sized instruction/memory/cycle evidence, history retention, deletion/billing guarantees or explicit unsupported claims, supported upgrades and complete operational disposition |

The [current handoff](../status/current.md) records progress against these gates.
The standalone, client and catalog witnesses use local peers. Their results
establish caller, custody and recovery behavior within those fixtures. Provider
enforcement, retention and charge closure require provider evidence.

The [standalone capacity measurements](standalone-capacity.md) qualify the existing
64-slot history profile for distinct objects, shared uses and reservations, including
cleanup and ordinary upgrade. They record platform execution-cycle charges and
allocated memory, not raw instruction counts or a sustained-use/D4 claim.

Product releases follow the [release procedure](../operations/releases.md).

Use owner-local behavioral tests for accounting, authority and state transitions.
Add an installed canister qualification package only when it tests real behavior.
Keep the provider/SDK boundary tests and Canic composition proofs at their owners.
Evaluate applicable legacy regression cases and adapt those that protect the
selected contract; requalify them against this implementation rather than copying
the old suite wholesale. Do not test invented package structure. Each increment
must leave the previously delivered journey usable and documented.

The following are service acceptance requirements. Section 12 identifies the
implemented local witnesses and their limits; this table alone does not claim
that the provider-facing or application-callback scenarios pass.

| Scenario | Required behavior |
| --- | --- |
| Two upload IDs identify the same provider object | One object owner; distinct references; releasing one cannot authorize deletion while the other lives |
| Same provider key, conflicting declarations | Reject before reservation/exposure; preserve original owner |
| Uploader knows another user's IDs | Refuse inspection/authority; neither uploader may mutate application references |
| First-reference release races grant consumption | Serialize cancellation or live-reference release; no later authority exposure from the cancelled grant |
| Final release races synchronous issuance or delivery of its committed reply | Cancellation first refuses issuance; issuance first retains exposure through Closing, even when its certified reply arrives later; no reissuance or reopening |
| Previously issued authority can still upload | Deletion acknowledgment does not settle; retain exposure until the qualified lifetime rule closes it |
| Caller revoked during provider operation | Record authentic original result; withhold newly forbidden authority/effects |
| Successful retain replayed after release | Return historical result without resurrection; current state stays released |
| Capacity exhausted | New admissions reject; inspection, admitted release and bounded outcome recording remain possible |
| Fresh request ID for unresolved object obligation | Reject bypass; retain original intent/outcome |
| Lost certificate reply | Recover the original usable proof under qualified bounds, or explicitly report blocked; registration alone and fresh issuance cannot pass |
| Unknown, stale or duplicate provider callback | Authenticate and correlate; no deletion permission from absence, no new owner or duplicate accounting |
| Old snapshot requested through supported management path | Refuse before load dispatch; this proves path refusal, not detection after a controller bypass |
| Supported upgrade with unresolved domain obligations | Drain runtime callbacks; preserve identities, references, counters, released states and uncertainty; no automatic redispatch |
| New work and late callbacks during drain | Refuse new admissions/effects while preserving authorized cleanup, historical replay and matched outcomes; timers cannot bypass the same gate |
| Stop timeout or lost management reply | Keep admission closed; recover the original attempt and observe platform status before advancing; no blind upgrade replay |
| Activation from attempt M arrives after a later drain N | Refuse M without reopening N, including after upgrade and after a lost activation reply |
| Upgrade hook rejects or reopen validation fails | Retain the appropriate closed instance; no reinstall, empty-state initialization or automatic start/activation fallback |
| Reopen invalid state or unknown management continuity | Remain non-effecting; no empty-state fallback or optimistic activation |
| Malicious root/length/manifest mismatch | Admission refuses under the qualified enforcement model; skipping the SDK does not bypass bounds |
| Multi-chunk download | Verify trusted original declaration; reject corruption, truncation, extra bytes and length mismatch without publishing partial output |

The rollback witness is deliberately scoped to the selected management policy.
An actual forced snapshot load bypasses its trust assumption; advertising automatic
post-restore fencing would require a different, separately qualified design.

## 10. Keeping the rewrite understandable

Keep one owner for each authority check, transition and accounting decision.
Record the consumer need and failure case for new durable state or background
work. Follow the [legacy research instructions](../../AGENTS.md#learn-from-the-predecessor-before-subsystem-work)
and [post-push review](../../AGENTS.md#post-push-review-focus).

## 11. Decisions still needed

| Decision | Recommended starting point | Must be resolved before |
| --- | --- | --- |
| Concrete consumer and asset | One small public-asset application, two authenticated users | D0 closure |
| Independent provider support | Complete §2's provider table for an authorized Rust host; no assumption from generated apps or old trials | First D0 gate, before API/persistence freeze |
| Provider deletion scope | Exclusive scope, immutable binding, one owner per actual object as selected in §5 | D0 identity freeze |
| Client experience | Owned browser transfer client is implemented; qualify the production integration | D1 transfer implementation |
| Funding custody | Operator-provisioned account; establish actual upload/storage/download liability and cutoff, no automatic top-ups | D0 contract, D2 verification and any paid operation |
| Catalog publication | Offline example requires verified reads; select the production application's trusted publication policy and await-safe cleanup | Integrated D1 application |
| Supported file sizes and churn | Values derived from representative assets and measured budgets | D1 configuration, then D4 sizing |
| Authority lifetime and closure | Qualify recovery, no-recreation rule, deletion and charge evidence; retain Closing otherwise | D0 protocol, D2 verification |
| Lifecycle entrypoint | Guarded install and maintenance are locally qualified; production provisioning, provider-call draining and fleet integration remain open | Effect-capable D1/D2 deployment and D3 composition |
| Sustained history | Retain finite pilot history; choose permanent stale-request refusal before any compaction | D4, before eviction |

These choices can change the proposal. They are not excuses to fill in gaps with
legacy mechanisms or implement a universal backend before choosing a consumer.

The revision selects application-owned references, predetermined first-reference
IDs, irreversible Closing, exclusive immutable provider scope, atomic registration,
outcome recording despite revocation and lifetime pilot replay protection. Those
rules no longer wait on an API designer to invent a policy. Provider-supported
field identities and enforceable bounds still require evidence.

## 12. Current implementation and evidence

This section describes the current experimental implementation. The
[current handoff](../status/current.md) owns delivery status and latest validation;
[the retained review at 4709158](https://github.com/dragginzgame/ic-blob-storage/blob/4709158fb9e0322e2313bd0ef2a7d20f4e97e281/docs/design/ic-blob-storage-design.md#12-evidence-and-review-scope)
preserves the earlier source inventory and incremental implementation history.
Historical passing tests and live trials are not qualification of this rewrite.

### Experimental local service model

The [local owner](../../crates/ic-blob-storage/src/local/mod.rs) composes manifest
admission, grants, the existing reference owner and reserved/live/unresolved
**declared-byte** accounting. The installed Service persists this policy under the
[stable storage contract](stable-storage.md); there is no second durable policy engine. The heap model alone must not
back real uploads. Hosts supply captured callers and time, never client-selected
identity fields. One installation has one immutable application authority.

Root plus declared length provisionally identifies a matching use within one
hypothetical fixed provider binding. Conflicting lengths and competing reservations
refuse. Matching use of an Open object attaches another reference, with no new
registration right or additional stored-copy accounting. The provider's actual
object/deletion identity remains a D0 input.

Each admitted root permanently names its original upload. Release of the known
first reference before registration cancels its grant; explicit expiry records a
different historical state. Both free the byte reservation but retire the root.
Neither fresh IDs nor another uploader/deadline can restart it. Final release of
a registered object makes it Closing. No identity eviction or settlement exists.

`register(caller, root, now)` follows that original upload and rechecks uploader,
disposition and deadline in one synchronous transition. Exact authorization replay
returns the original request and current disposition; registration replay refuses.
Inspection never returns a usable provider proof. The Wire host exposes this local
transition. The separate qualification host now mounts the experimental root-only
issuer and callback profile, with CLI request custody/recovery; the production
standalone host still exposes neither provider endpoint.
The [application boundary](application-boundary.md) specifies root ambiguity and
remote publication/cleanup rules.

Application-only reference inspection derives the immutable root and Reserved,
Live, Released or Retired status from existing records, including at capacity.
Object inspection derives the original upload, optional retention and live count.
Absent retention means never registered; a released reference may coexist with an
Open object. Registered history and Closing do not establish availability or
settlement. Neither projection adds a persistent index, flag or mutation authority.

Admission checks R + L and R + E and reserves lifetime record slots. Registration
transfers R into L/E; attachment counts no additional copy; final release removes L
only. Occupied slots derive from the maps. Ordinary domain errors precede mutation;
a later persistence or reply-encoding failure must trap so the IC rolls back
the whole synchronous message. Cleanup updates admitted records without requiring additional receipt slots.

### References, integrity and application example

The [reference owner](../../crates/ic-blob-storage/src/references/mod.rs) keeps
bounded lifetime slots, irreversible Closing and non-resurrecting retain replay.
Unknown release does not mutate state. It is used by the local model and Service,
not a test-only alternative. `make test-references` checks its transitions;
`make test-local` checks composed permissions, accounting and durable reopening.

The [verifier and manifest preflight](caffeine-contract-review.md#implemented-local-read-verification)
use the reviewed SDK 1.1.2 tree/metadata algorithm. Verification requires an original
trusted declaration, bounded appends and successful transport EOF; corruption,
truncation and extra bytes refuse. Manifest consistency does not authenticate length
or establish provider enforcement. The linked implementation/reuse records own the
adapted first-party sources and frozen vectors; `make test-caffeine` checks them.

The [offline asset example](../../crates/ic-blob-storage/examples/local_asset/main.rs)
uses two synthetic users, one multi-chunk fixture and named catalog references.
`make example-local` exercises verified publication, cancellation, corrupt-read
refusal, collision cleanup, replacement while another use survives and final release
with unresolved exposure retained. `make test-example-local` checks EOF failures,
truncation/trailing data, cancellation and exact catalog mutation rules.

Its private catalog stores reference IDs, not another liveness ledger. Publication
checks the exact authorization/reference; exact replay preserves the existing use.
Removal compares the expected reference so a delayed request cannot remove a
replacement. These synchronous heap operations are neither a persistent application
catalog nor an atomic remote transaction. The separate [reference application](reference-application.md)
now qualifies durable catalog decisions and actual callback interleaving. Provider
transfer remains unqualified; [application-boundary.md](application-boundary.md)
owns that integration boundary.

### Selective legacy reuse

Legacy review is read-only at `25bed1352f3d2b9659f0d2583f50fa9af859ea84`.
The table records the retained rules and deliberate replacements. Detailed source
and regression links for the earlier slices remain in the pinned review above;
provider and application companions retain their own source/reuse records.

| Boundary and inspected evidence | Retain or adapt | Replace or omit, and why |
| --- | --- | --- |
| [Lifecycle transitions](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage/src/model/lifecycle/transition/mod.rs) and [tests](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage/src/model/lifecycle/tests.rs) | Occupied released identities, unknown-release refusal, irreversible final release; nonzero 128-bit IDs | One reference owner replaces separate transition/receipt layers; admitted release needs no new receipt slot |
| [Root claims](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage/src/model/lifecycle/roots/mod.rs), admission/clock checks and status boundaries | Original root lifetime, immutable replay, caller/deadline checks, reservation first; historical registration distinct from current liveness | Derive mappings/projections from this model; no tenant/generation indexes, duplicate status ledger or provider claim |
| [Host reopening](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-canister/src/ops/mod.rs) and [installed lifecycle regressions](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/qualification/ic-blob-storage-pocketic-tests/tests/standalone_lifecycle/mod.rs) | Validated fresh/open distinction, replacement-config refusal, preserved released obligations and closed admission | One bounded record and trusted management path; no per-owner recovery fences, platform-history engine, automatic resume or fixed cooldown rounds without a fixture need |
| [Signed-update custody](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-cli/src/native/signed_update/mod.rs) and [claim regressions](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-cli/src/native/signed_update/tests/mod.rs) | Original bytes, durable claim before dispatch, refusal of partial claims, bounded binding checks, observation without renewal | Host FS and Platform APIs serve five explicit maintenance operations; no generic dispatch/report engine or imported recovery custody |
| [Configuration projection](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage/src/ops/service/installation/configuration/mod.rs) and native inspection/recovery owners | Installed versus proposed state, explicit signer/root, original outcome versus current state, recheck after await | Replicated management inspection plus manager/attempt gate; no sealed continuity proof or snapshot detection claim |
| [API owner](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-canister/src/api/mod.rs) and operations boundary | Pre-copy bounds, explicit codecs, trapping reply failure, one service owner | Three explicit Platform entrypoints replace catalog/manual reply machinery; no second executor or replacement framework |
| [Provider review](caffeine-contract-review.md) and [application evidence](application-boundary.md#evidence-and-acceptance) | Trusted declaration/metadata, original grant resolution, exact intent matching, liveness distinct from retry permission | No patched transfer SDK, certificate journals, tenant routing or application recovery store without the selected provider/consumer contract |

The verifier/manifest companion identifies adapted source separately. The control,
host, management and example slices retain/requalify invariants without copying
legacy implementation. No legacy state, credential, provider obligation or journal
was imported. The sibling was absent during review; its recovery custody was not
opened or reverified. Read its LEGACY.md before separately authorized recovery.

### Qualification boundaries

| Current witness | Established here | Still outside its claim |
| --- | --- | --- |
| `make test-standalone` | Actual host caller rules, bounded history, drain/reopen and retained state; optional explicit predecessor artifact | Provider protocol, arbitrary schema migration or forced-snapshot detection |
| `make test-endpoints` | Raw frame compatibility, pre-copy rejection, exact/excess limits; separate installed encoding-failure rollback probe | Async provider callbacks or a second production host |
| `make test-signed` | Actual signatures and verified replies, identity separation, original upload inspection after discarding a reply, non-resurrecting cleanup | Application-canister forwarding/callback races, network-fault recovery or usable certificate recovery |
| `make test-application` | Durable application catalog, actual inter-canister identity, cancellation during replicated inspection, interrupted cleanup, bounded history and same-format application upgrade | Provider transfer, certificate recovery, arbitrary migration or snapshot continuity |
| `make test-management` | Actual native custody, original-request observation, stop/upgrade/start/activation and populated state across a different artifact hash | Mainnet, macOS execution, fresh provisioning, arbitrary replacement compatibility or controller bypass |

Canic's [composed witness review](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/application-boundary.md#composed-witness-reviewed--2026-11-15)
records its adapter, embedded catalog and retained installed evidence. Canic owns
that qualification; this repository does not duplicate its suite or claim fleet
management is complete. Blob owns service semantics. Public provider
and IC references establish only the specifically cited constraints. D0 remains
open; local passing checks cannot turn historical traffic into a supported contract.
