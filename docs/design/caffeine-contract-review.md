# Caffeine integration contract review

This design and qualification history records provider observations, selective
legacy reuse, local experiments, and proposed acceptance criteria. Versioned
recovery notes apply to their original artifacts and custody. For current
integration and next actions, see the
[application contract](application-boundary.md#callers-and-placement) and
[current status](../status/current.md).

## Shipped behavior

The released library provides upload grants, references, declared-byte
accounting, and streaming verification against the application's original
root, length, and metadata. The optional Caffeine certificate adapter supports
uploader-bound local registration in an embedding host. The standalone host
exposes Blob's local Wire methods. API and persistence remain experimental.
[Library integration](../../crates/ic-blob-storage/README.md)
· [Local walkthrough](../../README.md#get-started-locally)

## Open provider decisions

Supported enrollment, namespace scope, enforced limits, proof recovery and
lifetime, and deletion and charge closure remain open. There is no positive
live gateway upload and readback witness for this rewrite. The November 15
observations below record a payer deposit and credit, a temporary link that
allocated 1B cycles, an owner-call refusal, and a missing-object HTTP 404.
The [provider feasibility gate](ic-blob-storage-design.md#d0-first-gate-supported-independent-caffeine-access)
and [contract questions](#contract-answers-still-required) define the remaining work.

## Evidence and its limits

Legacy sources below are pinned to
`25bed1352f3d2b9659f0d2583f50fa9af859ea84`. Provider sources are pinned to
`caffeinelabs/skills` at `59b9b29a4fad3828677c8b80ead0e06fdb40987e`, whose checked-in
frontend package identifies itself as `@caffeineai/object-storage` 1.1.2. This is
a source selection for review, not a registry-freshness claim or dependency adoption.

| Evidence | What it establishes | Limit |
| --- | --- | --- |
| [DFINITY Rust example][dfinity-example] and [implementation][dfinity-storage] | Published independent deployment, account funding/linking and exact Rust callback shapes | Example source, not fresh enrollment or proof of gateway enforcement; unsafe sample policies are excluded below |
| [November 15 mainnet observation](caffeine-observation.json) | Funding, installation, temporary link/allocation/removal, retained owner-call refusal, reported gateway budget and one missing-tree HTTP response | Neither reported budget nor a negative read proves upload admission, callback compatibility or charge cutoff; query observations are not consensus-certified contracts |
| [Legacy standalone trial summary][trial] | Reports two distinct authenticated uploaders, one original certificate call and two gateway PUTs each, and independently root/byte-verified 1 KiB downloads | Historical 0.73.0 behavior; private journals/artifacts were not revalidated; no representative multi-chunk or application-catalog acceptance |
| [Legacy provider setup summary][funding] | Reports a separate payer, deposit/sweep, payer-to-owner relationship, owner allocation and spendable gateway credit | No general enrollment guarantee, namespace exclusivity, itemized price or charge cutoff |
| [Legacy deletion follow-up][gc-readback] | November 5 summary reports the released object still DeletionPending, zero recorded acknowledgment attempts and an HTTP HEAD 200 | Historical observation only; telemetry is incomplete, HTTP may be cached, and neither origin deletion nor billing cessation was established |
| [Provider SDK][sdk] and [Motoko boundary][mixin] | Expose certificate method, transfer shapes and callback signatures | Client/helper source does not establish the gateway's server-side validation or failure semantics |
| [Current GitHub integration guide][hosting] | Says independently deployed exported apps must replace managed storage | Does not establish support for this lower-level arrangement; successful historical traffic does not settle support |
| [Caffeine #16 — Clarify object-storage GC callback contract for non-Motoko consumers][gc-issue] | Existing question covers key mapping, callback failure, deletion, replay and billing | Still open with zero comments when checked; no provider answer to adopt |
| [Rabbithole storage description][rabbit-storage] and [account integration][rabbit-account] | Independent consumer describes Caffeine-backed personal canisters; its public source funds the canister's own Cashier account | Motoko consumer implementation, not a Caffeine support commitment, server contract or live observation by this review |

Source, public guidance, retained legacy summaries and public Cashier reads were
used. The legacy trial's live references and unresolved charges stay with its owner.
The retained funding investigation read the authorized `canic-mainnet` balances and
used its configured signer to convert ICP to cycles, fund the fresh payer and
create and install one owner probe, then qualify a temporary payer link. No key
was exported, legacy journal resumed, certificate issued or object uploaded.

The [probe observation](caffeine-observation.json) records the installed owner
and its bounded observations. Preserve the signed requests, dispatch records and
readbacks in private operator custody. Do not reinstall or recreate the owner,
repeat the mint or payer deposit, repeat the refused zero-attachment top-up, or
add another payer link. Reconcile any uncertain operation against its retained
dispatch and readback before considering further work. The earlier provider
clarification was never sent.
[Original custody record](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/caffeine-contract-review.md#funding-preflight-and-authorized-mint--2026-11-15)

## Candidate protocol: what actually crosses the boundary

The client calls the Rust host's external Candid method
`_immutableObjectStorageCreateCertificate(text)` with the provider root. Its reply
is a record containing `method = "upload"` and `blob_hash`. The IC certifies that
ingress result; the client extracts the v4 response certificate and supplies it
to Caffeine. The plain record is not itself a signed certificate.
This path needs **no host-to-provider certificate acquisition call**. The legacy
[issuer][issuer] synchronously commits registration and possible exposure before
returning that record. Its [boundary tests][issuer-tests] exercise actual-uploader
checks, expiry/revocation, first-reference creation and repeat-issuance refusal.
The [release/issuance ordering rule](ic-blob-storage-design.md#object-transitions-and-closure)
therefore has no pending acquisition callback: cancellation first prevents issuance;
issuance first records exposure that survives late delivery of the certified result.
The local regression exercises both registration/cleanup orders, not IC delivery.

| Boundary | Observed shape | Consequence for the rewrite |
| --- | --- | --- |
| Host certificate request | Root only; no Blob upload ID | Root is a locator. Resolve exactly one eligible grant using the captured caller and immutable installation binding. Reject ambiguity; never select an arbitrary upload |
| Certified application reply | Operation and root; no explicit length, application expiry, reference ID or project/bucket | Local checks on those fields are not proof the provider enforces them |
| SDK tree PUT | `/v1/blob-tree/`; tree, bucket, declared byte count, owner canister, project, headers and certificate under `OwnerEgressSignature` | Establish which fields the gateway binds to authority and which are client assertions |
| SDK chunk PUT | `/v1/chunk/`; raw bytes with owner/root/chunk/index/bucket/project selectors; no certificate in this request | Qualify how prior tree authorization bounds later chunks and how long those chunks remain admissible |
| SDK direct read URL | Owner, project and root selectors | A URL shape is not proof of deletion scope, bucket isolation or incarnation identity |

Do not add our upload IDs or expiry fields to the provider reply and assume the
gateway enforces them. Do not infer uploader-bound usage from local acquisition
authorization: the inspected transfer sends the certificate, not a separate
uploader proof. Treat it as potentially bearer authority until the provider
contract establishes otherwise.

Eligibility must cover historical ambiguity as well as simultaneous grants: a
delayed root-only request must not consume a later grant for the same uploader/root.
The [application boundary](application-boundary.md#provider-facing-identity-gate)
selects refusal of another upload lifetime for every admitted root, including
cancelled/expired unexposed grants. The local model retains the original root claim;
an actual host must preserve that rule when mapping the provider request. This
local restriction does not qualify provider scope, proof recovery or closure.

The root commits to a chunk tree and metadata, not merely the raw file digest.
The SDK constructs 1 MiB chunks and includes a content-length metadata header;
its tree request also carries a separate byte count. These are useful candidate
checks, not evidence that malicious traffic cannot store more than admitted.

## Contract answers still required

| Contract | Available evidence | Required answer before selecting the profile |
| --- | --- | --- |
| Independent enrollment and account | Published Rust recipe, current ABI and this checkout's acknowledged fresh payer funding | Qualify one fresh owner binding, callback profile, owner/gateway credit and actual charge attribution; payer funding alone is not Rust-host enrollment |
| One provider-object owner | SDK uses owner/project/root plus bucket on writes; callbacks provide binary keys | What exact tuple identifies deletion scope? Are keys tree roots, chunks or both? Can another installation affect retention? Require exclusive scope or an independent retention handle; a local namespace number is not proof |
| Exact bounded effect | Metadata/tree commitments and client byte count | Does the gateway reject inconsistent length/header/tree/chunk sizes and extra or substituted chunks? Which limits also bound partial/duplicate uploads? Until qualified, counters are declared usage, not a proven physical bound |
| Authority recovery | Original request identity can be retained and its IC result queried | Will the gateway accept the recovered proof, within what window, and can the SDK resume with it without another certificate call or unsafe PUT replay? Absence of a result is not proof of no effect |
| Lifetime and final release | Host can refuse new issuance; no revocation/expiry field in its reply | What invalidates an issued certificate and an accepted unfinished tree? Can either recreate storage or charges after release/deletion? Include delayed chunks and recovered certificates, not just initial PUT |
| Deletion and settlement | Three callbacks exist; helper prunes local runtime bookkeeping | What is authenticated confirmation evidence of? When are origin bytes gone and all attributable charges closed, including late writes? |
| Charging and caps | Historical credit was spendable; retail guide describes upload/storage/download charging | What are this account's actual terms and enforceable limits? Balance exhaustion, relationship expiry, zero usage counters and local release do not prove cutoff |

The [retail billing guide][billing] says existing files continue to be served and
storage charges accrue after credits run out. It is a warning against assuming
prefunding bounds liability, not a specification of the trial's cycles account.

If closure cannot be established, final release remains **Closing**, retains its
outstanding exposure and consumes the relevant finite capacity. No timeout,
operator assertion or locally invented receipt may convert it to Settled.
If supported independent access is ruled out, return that product choice to the
maintainer; successful substitutes cannot resolve it.

### Field enforcement required before registration

The local manifest and read checks now make the remaining boundary concrete.
This matrix describes the reviewed SDK protocol, not a new wire schema. The
future host must authorize one immutable declaration before returning the
certified method/root reply. That reply alone does not explicitly bind every
field in the transfer request.

| Input | Blob's local responsibility | Provider guarantee still needed |
| --- | --- | --- |
| Caller, upload ID, first reference and grant deadline | Capture the actual caller; resolve one eligible grant; consume it and record possible exposure atomically before reply | Whether the resulting proof is bearer authority; validity after local expiry, revocation or final release |
| Root and ordered leaf hashes | Check bounded count and tree consistency with original metadata | Tree/root and chunk/hash/index validation, including rejection of extra leaves and oversized full/final chunks |
| Declared bytes | Check local byte limit and implied leaf count; compare the immutable declaration on retries | Reconcile `num_blob_bytes`, actual accepted chunk sizes and total accepted bytes; hashes alone do not authenticate length |
| Original metadata | Bound and normalize for the root; the future admission path must check any required Content-Length value against its declaration | Bind the accepted headers to the root and reject conflicting size assertions; the current preflight deliberately does not interpret HTTP headers |
| Owner, project and bucket | Use the immutable selected installation binding | Define which fields are bound to the proof and the actual deletion/charge scope; a client-supplied selector is not an isolated namespace |
| Callback binary key and authenticated sender | Resolve the qualified key to the existing owner; preserve unknown/mismatched obligations | Define key encoding, root-versus-chunk meaning, sender discovery and whether confirmation acknowledges permission, deletion or another event |

Host validation and provider enforcement are separate obligations. A successful
read against a trusted declaration establishes integrity of that read, not an
upper bound on what a malicious upload request could store or charge. Until the
provider bound is established, any byte accounting remains **declared usage**.

### Qualification sequence and stopping points

D0 selects evidence-backed rules and explicit limitations; D1 implements them
and checks the installed host with labelled substitutes. Bounded D2 experiments
against a fresh installation may refine those rules without closing unknown
guarantees. The maintainer has authorized Caffeine calls when ready and local
installed-host testing before D0 closes. The current local host keeps provider
effects disabled. D0 does not require a live test of an unimplemented host. A
successful D2 sample cannot supply missing general guarantees about old proofs,
namespace isolation or future charges. A protocol change found during D2 returns
to design review before the affected API/persistence model is accepted.

The next useful evidence is fresh enrollment under the published Rust recipe and
independent qualification of the matrix above. No provider response is required
to conduct that work. The October [legacy discovery][gc-discovery] and
[contract follow-up][gc-contract-followup] already looked for gateway semantics;
they found helper/runtime behavior, not a server contract. The November deletion
follow-up still did not establish closure. These are reasons to keep D0 open,
not evidence that no such arrangement can exist. Fresh public interface queries
are permitted; never resume legacy objects through the rewrite.

The public [troubleshooting guide][troubleshooting], read on 2026-11-14, describes
background removal after references disappear and client chunk retries. It does
not specify the Rust callback key mapping, certificate cutoff or in-progress
upload closure. Its suggested wait is not a protocol expiry or settlement rule.

Use the following cases to prepare D1/D2 qualification and refine D0's supported
limits. An unknown guarantee remains unknown; it must not become a local promise.
These are planned witnesses, not runnable tests or passing results. Start with
the existing deterministic 5 MiB + 17 byte fixture and a small file; those are
test inputs, not selected production size limits.

| Witness | Required observation |
| --- | --- |
| Valid control and namespace binding | Fresh supported Rust-host account/binding; two authenticated uploaders; direct SDK transfer and read checked against the original declaration. A second reference shares one owner; first release cannot permit deletion |
| Inconsistent size assertions | Separately vary tree byte count, root-bound Content-Length and full/final chunk lengths; include a root-consistent declaration whose leaf bytes have a different length. Observe the specified rejection boundary and disposition of partial effects, not just an HTTP error |
| Invalid tree or chunk | Substitute/reorder a leaf, append an extra leaf or use an incorrect index; retain the original control result and exact request identity. The gateway must enforce the selected object bound even when the SDK is bypassed |
| Binding substitution | Within separately owned test scopes, vary owner/project/bucket while holding the proof fixed. Outcomes must match the documented scope, without granting an independent deletion owner for shared storage |
| Lost authority reply | Recover the original IC result by request identity and show usable provider acceptance under the selected lifetime rule, or report blocked. Inspection of a local registration is insufficient; do not obtain a fresh certificate to make this case pass |
| Final release and escaped authority | Release while proof delivery or a chunk is delayed; then exercise the permitted expiry/revocation boundary. New local issuance stays refused; any late accepted effect stays recorded. No deletion acknowledgment alone releases exposure |
| Exact closure | Correlate authenticated messages to the exact object and show the selected authority cutoff, origin deletion and separate charge cutoff. Empty/aggregate callbacks, balance changes, HTTP 200/404 or elapsed time cannot substitute for that evidence |

Each eventual live plan must name its fresh account/scopes, exact objects and
request limits, funding/charge terms, permitted replay, observation deadline and
custodian for unresolved obligations. A deadline stops observation; it does not
settle an object. There is no live transfer runner or installed live Blob service.
The separate `qualification/` workspace exercises the real standalone host and
the single-use enrollment probe. Keep pure checks beside their owner.
The probe's one intent/result record exists to prevent duplicate enrollment
effects, not to introduce a parallel object ledger or a general funding framework.
[Original probe qualification](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/caffeine-contract-review.md#single-use-enrollment-probe--local-qualification-for-01008)

## Catalogue completion and recovery

[Blob Storage #6](https://github.com/dragginzgame/ic-blob-storage/issues/6) depends
on D0 account and namespace binding and a D2 positive upload witness. The catalogue
must retain the installation, original grant ID and exact declaration before
dispatch. The existing `Inspection::Upload(id)` recovers local grant state. The 2026-11-27 registry check still selects SDK 1.1.2.
Local registration, a caller-supplied root, successful HTTP PUTs and
verified readback of content by root each leave the grant-specific provider
decision unknown. Identical content can predate this grant.

To qualify completion, observe a supported provider decision in the selected
account and namespace, correlate it with the original grant and root, lose its
reply, then recover the same decision without issuing a second upload. Exercise
a different grant for the same root, substituted roots, pending work and explicit
provider refusal. A timeout leaves the decision unknown. Existing custody records
contain no such positive decision. Keep remote catalogue publication disabled
while this evidence is outstanding.

## Recovery and SDK disposition

Rechecked the [npm latest metadata](https://registry.npmjs.org/@caffeineai%2fobject-storage/latest)
on 2026-11-15: the published package remains **1.1.2**. Its
[registry archive](https://registry.npmjs.org/@caffeineai/object-storage/-/object-storage-1.1.2.tgz)
matched the registry's SHA-512 integrity before inspection; no package scripts
were installed or executed. The published declarations and `StorageClient.js`
confirm the capability limits below, independently of the legacy patch.

The reviewed [public declarations][sdk-api] expose `putFile` and `getDirectURL`.
They do not expose prepare-before-admission, existing-certificate resume, or
per-client transport/retry controls. The source automatically retries tree and
chunk writes and uses up to ten upload workers. `putFile` returns a root after
workers finish; it does not require a provider-signed completion receipt, and its
worker ignores the chunk result's `isComplete` value. A returned root or 100%
progress must not become Blob's availability flag.

The [legacy patch description][patch] documents preparation of a retained file
handle and per-client transport, retry and concurrency controls. Those supplied
real missing capabilities, not incidental convenience. Its one-use prepared
handle is ephemeral and is not, by itself, a resumable-upload solution. Do not
import this patch or copy the SDK's implementation. The maintainer has now
authorized an independently owned minimal client instead of waiting for an
external package to expose these controls.

**Selected disposition:** do not adopt 1.1.2's `putFile` as the rewrite's transfer
path yet. It cannot accept the CLI's recovered certificate through its public API,
and a new `putFile` call acquires new authority before repeating transfer. Its
three automatic PUT retries and ten workers cannot be disabled per client through
that API. DFINITY's pinned example uses the same pattern and supplies no supported
alternative. On 2026-11-15 the maintainer replaced the external-SDK-only constraint
with a minimal Blob-owned transfer client: immutable preparation, existing proof,
serial PUTs and no automatic retries. This supersedes the earlier prohibition on
an owned transfer implementation, not the exclusion of legacy patches, private
method overrides or global fetch interception. SDK capability is no longer the
implementation dependency; live provider qualification remains open.

The first [browser client](../../clients/browser/README.md) now prepares bounded
immutable files and the candidate tree, then sends one tree PUT and serial chunks.
Its byte-transfer entry point has no IC/Storage/npm runtime dependency. Its required
caller-owned durable claim precedes all PUTs; one-use handles alone are not cross-restart replay
protection. Certificate authentication can use the optional Platform-backed
browser adapter above or the caller's existing IC client. HTTP acknowledgments
are not availability or settlement. The optional bounded claim database introduces
no general resume engine, transfer scheduler or replacement service ledger.

Twenty-two Node Web API tests cover original Rust/SDK root vectors, input/proof
mutation, bounded admission/replies, durable-claim ordering, concurrent-use refusal,
serial chunks, cancellation/deadline and no retry after errors. Two tests use real
Fetch against owned loopback HTTP, including redirect refusal; the others control the transport boundary.
`verifyRead` requires HTTP 200, original metadata, exact length/EOF and the original
root before returning immutable bytes. Tests include multi-chunk corruption,
truncation, arbitrary stream boundaries and interrupted reads.
`readVerified` adds a single explicit GET, original-declaration snapshot and one
fetch/verification deadline, without credentials, redirect or automatic retry.
`target/01009-reconciliation-browser.log` records the local pass. This is not a deployed
browser or Caffeine acceptance witness. The user's instruction to work around the
Storage rewrite is met by this storage-independent client work; existing funded
probe state is preserved, with no raw-memory or combined-record workaround.

The installed local composition now joins the real issuer and original proof
recovery to `blob claim-transfer`, Node Fetch and an owned loopback HTTP peer.
The CLI re-authenticates the exact proof digest and original certified request
before publishing a permanent transfer claim within existing root custody.
An altered signature causes no PUT. A new process with a new prepared handle and
gateway cannot replay the claimed root. The successful read matches its original
declaration, and final release still leaves three declared bytes unresolved.
`target/01009-transfer-installed-recheck.log` records that witness. This peer only
acknowledges and serves fixture bytes; it is not a Caffeine implementation or proof
of Caffeine acceptance. Application permission remains separate from proof validity.

The [reference-app composition](reference-application.md#transfer-and-verified-read-composition--development-01009)
extends this to a six-chunk file and the real catalog. HTTP acknowledgment and a
corrupt read do not trigger publication; cancellation during transfer or readback
survives late completion. No application endpoint or state format changes.
The composition also cuts the final upload response after all chunks arrive,
interrupts readback and kills the client during a pending chunk reply. Fresh
processes refuse replay without modifying original proof/intent bytes; drafts stay
unpublished and explicit cleanup retains full exposure. Three further scenarios
inspect the original draft and reconcile through a fresh read-only process: verify
the already-received bytes and request publication, reject corrupt content, or
refuse late publication after cancellation. They send no new PUT or issuance and
retain the original claim; publication itself remains an application mutation.
The ten scenarios use independent installations. Both affected installed cases
pass in `target/01009-reconciliation-installed.log`; other issuer checks remain in
`target/01009-publication-installed.log`. These are owned HTTP peers, not a provider
retention, power-loss or automatic recovery witness.

The pinned legacy [certificate client][certificate-client] and browser README
retain the same original-proof, no-reset and verify-before-use lessons. Its browser
database, worker bridge, per-request journal and patched SDK are not required for
this single-attempt native custody consumer. We reuse the existing Host FS owner
and shared hash routine instead; no legacy implementation or recovery record is
imported. The browser adapter above now qualifies local proof/custody/transport;
a deployed application still needs its continuity and permission arrangement.

The [legacy certificate client][certificate-client] retains the signed ingress
envelope/request ID before dispatch and can query the original IC request status.
It verifies the certificate, original request and expected reply before recording
the outcome. That is a useful recovery approach to evaluate through Platform.
It does not prove that a later certificate is accepted by Caffeine or that a
transfer may be restarted. Fresh issuance is a distinct authority exposure.
Registration inspection alone never recovers usable proof.

### Original request custody — development 0.100.9

`blob prepare-certificate` now signs offline and retains the exact original packet
with a bounded Wire intent. One permanent claim is keyed by trusted network-key
hash, issuer and root under a shared trusted custody directory; uploader and URL
are immutable bindings. Partial claims refuse replacement. `dispatch-certificate`
checks those bindings, packet digest, ingress expiry and tooling before publishing
a create-new dispatch marker. Marker publication precedes the Agent call and bars
subsequent/concurrent invocations regardless of outcome. Recovery continues to
inspect the original ID and cannot reopen the local object.

This is one application dispatch, not exactly one HTTP attempt: selected Platform's
Agent 0.49.3 may retry HTTP 429/503 six times with identical signed bytes despite
TCP retries being disabled. No fresh ingress signature is generated during
dispatch or recovery. IC duplicate-request identity is not evidence for provider
PUT idempotency. Copying/restoring custody or selecting another root directory
is unsupported; this is a trusted operator procedure, not rollback protection.
See the [command contract](../operations/storage-inspection.md#prepare-and-dispatch-an-original-certificate-request).

The local installed witness now prepares with the actual CLI, retains its packet,
refuses tampering and a partial dispatch marker, then races two CLI processes:
one claims dispatch and one refuses. It recovers the same result after final
release, acknowledgment and ingress expiry. Native coverage also checks that
incomplete preparation cannot be replaced. The intent traversal budget was
corrected after qualification exposed an undersized Wire node allowance; fixture
custody paths now use admitted physical directories. No live request was made.

A second installed case prepares a real signed request, then cancels its grant
before dispatch. The original IC result is an authenticated rejection; stable
state stays unchanged and recovery publishes no proof. It separately stops the
owned PocketIC HTTP gateway after preparation, observes CLI dispatch failure,
restores that gateway and authenticates an unknown original result. Both cases
retain the exact packet and permanent dispatch marker; neither another dispatch
nor preparation can bypass them. Unused reservations remain releasable by the
application. This tests a gateway outage before execution, not loss of a reply
after acceptance. The existing successful-recovery case covers discarded completed
results. Both affected cases pass in `target/01009-certificate-refusal-installed.log`;
no product behavior, dependency or live-provider state changed.

Closing/revocation can stop the cooperating client from requesting or forwarding
new authority. They cannot retract a certificate already held by that client,
nor prevent it from recovering an available original IC result. Provider lifetime
semantics must carry that part of the guarantee. Recording a delayed authentic
result preserves exposure without reopening the object.

### Authority lifetime: separate clocks — development 0.100.9

A focused re-read of the pinned [Caffeine SDK][sdk] and
[DFINITY client](https://github.com/dfinity/immutable-object-storage-example/blob/ef29e8a6e8063c6fe654cac53a3497cab585fefa/frontend/src/storage-client.ts)
found no explicit authority-expiry field in their tree authorization. The tree PUT
carries certificate bytes; chunk PUTs carry selectors and data without that proof.
Neither client source establishes the gateway's verifier policy or the lifetime
of an admitted unfinished tree. Static inspection of the already retained provider
CLI yielded no attributable server-side cutoff rule; TLS certificate error strings
are not evidence about upload authority. The artifact was not executed.

The [IC HTTPS specification](https://docs.internetcomputer.org/references/ic-interface-spec/https-interface/#request-read-state)
defines read-state expiry independently of the original call and includes certified
state time in its response. Its call-history rules permit response data to disappear;
they do not provide this application with guaranteed indefinite recovery. These are
IC transport rules, not Caffeine upload limits.

| Boundary | What it controls | What it does not establish |
| --- | --- | --- |
| Blob grant deadline | Whether local registration may first occur | Revocation of a previously committed reply |
| Original call `ingress_expiry` | Admission/processing of that IC request | Expiry of provider authority derived from its successful reply |
| Read-state expiry and certificate time | Admission of the new read and authentication of the observed IC state | A new issuance, an original issuance timestamp, or a provider upload cutoff |
| IC response-history retention | Whether the original reply remains recoverable | Invalidation of certificate bytes already held elsewhere |
| Provider authority/unfinished-tree lifetime | Must bound tree acceptance, delayed chunks and possible recreation | Still unqualified by the reviewed client sources and local tests |

The installed regression now signs its original request with a 120-second ingress
window, completes it once, releases the final reference and records acknowledgment.
It preserves an authenticated pre-expiry certificate, advances the simulator past
the original expiry, executes certification rounds and runs a fresh recovery CLI.
Platform's bounded historical verifier authenticates a **later certificate time
strictly after the original ingress expiry**, with the same request ID and exact
reply. Original packet bytes and Blob accounting remain unchanged: zero live bytes,
one unresolved declared byte. No new certificate-issuance request is submitted in
this recovery step. The first clock-only fixture failed the time-window assertion;
explicit rounds were required before asserting a newly certified state.

The earlier 60-second witness passed in `target/01009-certificate-lifetime.log`;
the current custody witness uses the CLI's 120-second ingress. Platform's historical
verifier remains qualification-only. Neither interval is a provider TTL or mainnet
retention promise.

**Selected rule:** never settle exposure because a grant/ingress deadline passed,
a certificate looks recent/old, or original history became unavailable. A fresh
certificate can authenticate an old reply. If a gateway relies only on certificate
age, recovering the old reply could refresh that age while history is retained;
this is an inference to test, not a finding about Caffeine's deployed verifier.
Closure still requires a provider-enforced cutoff covering accepted trees and chunks.

For a future bounded live trial, distinguish the first tree PUT using the original
call proof from the first tree PUT using a recovered proof, on separately retained
test roots under the same selected owner/configuration. A valid original-proof
control is needed before attributing a recovered-proof refusal to proof format or
age. Do not retry a possibly accepted PUT to obtain this comparison. Final-release
and delayed-chunk cases remain separate exposure-bearing experiments. The existing
live owner's lifecycle/Storage boundary and request custody must be qualified first;
no upload, migration, account change or new funding was performed for this review.

## Retention callbacks and selective legacy reuse

The [provider mixin][mixin] exposes a public positional liveness query, a
gateway-authorized deletion list, and a gateway-authorized confirmation update.
The [helper][storage] obtains gateway membership from the configured Cashier's
`storage_gateway_list_v1`; it also contains automatic refill behavior, which is
outside the rewrite's scope. Gateway membership is not equivalent to operator or
controller status.

The legacy [callback profile][gc] protects unknown roots, keeps reservations/live
references protected, bounds batches, validates a whole acknowledgment batch
before mutation and retains acknowledged lifetimes. Its acknowledgment is
deliberately separate from physical deletion and billing settlement. Preserve
these distinctions; qualify the conservative unknown-root response against the
real protocol rather than copying Motoko's weak-reference absence semantics.

| Legacy component reviewed | Reuse decision and reason |
| --- | --- |
| Issuer and its boundary regressions | Retain commit-before-reply, actual-uploader authorization, current-state recheck and no second issuance on uncertain exposure. Adapt to one provider-object owner rather than importing the old installed store graph |
| [Manifest model][manifest] and [manifest regressions][manifest-tests] | Adapt the bounded root/metadata consistency check into local preflight below. Keep actual-byte verification in the streaming owner. Its own test accepts a consistent tree with a false declared length, then rejects actual bytes: admission consistency is not byte-length authentication |
| Certificate transport | Retain original-request recovery and authenticated-result matching requirements. Reuse Platform capabilities and only the client state required by the selected protocol; do not import the whole browser/native journal system |
| Callback profile | Retain authentication, conservative unknown handling and acknowledgment/deletion/settlement distinctions. Requalify keys and closure before exposing deletion permission |
| SDK patch, funding and restoration machinery | Do not carry over. SDK capabilities need an external dependency solution; automatic funding is excluded; the rewrite selects a narrower management policy. Old installations keep their original recovery tools |

The initial review carried over no code. The subsequent local integrity checks below
selectively adapt first-party hashing and manifest checks; they adopt no legacy
service state or recovery records.

## Implemented local read verification

In development version 0.100.1, [RootVerifier](../../crates/ic-blob-storage/src/caffeine/mod.rs)
implements the reviewed SDK 1.1.2 tree computation for independently verifying a
received stream. The npm registry was checked on 2026-11-14 and still identifies
1.1.2 as latest; no new SDK preparation/resume capability was found in that API.
This selects a local integrity algorithm, not an account/object identity, upload
protocol guarantee or persistent representation. D0 remains open.

Adapted first-party sources at the legacy revision above are the
[streaming hasher][legacy-hasher], [metadata normalizer][legacy-metadata] and
[root verifier][legacy-verifier]. Retain the fixed-size chunk frontier, odd-tree
padding, original metadata, exact offsets and pre-mutation checks. Combine the
hasher/verifier into one owner. Omit raw-digest computation, leaf observers,
manifest builders, out-of-order/checkpoint modes and transport/file handling:
the current consumer need is one sequential comparison to an already trusted root.
Unlike the old whole-content SHA-256 computation, only individual bounded chunks
are hashed, so declared file length is bounded by the configured u64 limit.
No whole-file allocation follows from that declaration.

The [eight streaming tests](../../crates/ic-blob-storage/src/caffeine/tests.rs) adapt
legacy rejection/integrity scenarios and use selected frozen
[SDK algorithm vectors][legacy-vectors], including multi-chunk, odd-tree,
repeated-leaf and ECMAScript metadata cases. Expected roots are retained external
observations rather than generated by the implementation under test. The vector
record identifies the observed source hash and input recipe; its unusual Unicode
metadata cases test hashing, not HTTP validity. No live-provider observation or
fresh SDK execution is claimed by running these Rust tests.

`sha2` 0.11.1 is the direct dependency for integrity checks, inherited from the root with
default features disabled. The crates.io index identifies it as the latest stable
non-yanked release at selection time. Existing approved SHA-256 owns the provider
commitments; no cryptographic primitive is implemented here. This owner-local
slice needs no installed-host `qualification/` package. Its public API remains
experimental. Browser upload preparation and transfer still belong to the SDK.
The later local control model separately uses Platform Types for caller identities.

## Implemented local manifest preflight

The 0.100.1 checkpoint adds [check_manifest](../../crates/ic-blob-storage/src/caffeine/manifest.rs)
for bounded checking of a proposed declaration before any future authorization.
It adapts the length/count/metadata/root checks from the first-party
[manifest constructor][manifest] at the pinned legacy revision. The caller supplies
root, declared length, ordered leaf hashes and original metadata. Limits reject
excess length/count before hashing; the existing metadata and tree functions own
both streaming and manifest rules. The check borrows the leaves and returns only
success/failure, retaining no manifest, receipt or authority.

This is a local consistency preflight, not an SDK wire decoder or a final admission
decision. Decoders must bound inputs before allocating them. Unlike the legacy
manifest object, this slice needs no owned chunk vector, range API, per-leaf read
verification, builder, checkpoint, serialization or extra dependency. Those had
different consumers; the rewrite currently needs only preflight and sequential
read integrity. The experimental Wire host now calls this preflight through the
library service; the production provider/client boundary remains unimplemented.

Four additional owner-local tests adapt [legacy failure cases][manifest-tests]
and check frozen SDK leaf/root observations. They cover full/partial and uneven
trees, reordered/corrupted/replaced leaves, metadata substitution, budget/count
refusal and a consistent manifest with a false length. An `abc` leaf also matches
declarations of one, four or 1 MiB of content: its hash does not authenticate any
of those lengths. Checking actual bytes rejects the false declaration. Success
therefore cannot justify a conservative exposure bound or issuance by itself;
provider byte enforcement remains a D0 gate. No live provider claim follows.

## Next implementation boundary and acceptance

The maintainer-approved [experimental local model](ic-blob-storage-design.md#experimental-local-service-model)
rehearses the synchronous transition below with declared-byte accounting. Its
[installed profile](ic-blob-storage-design.md#experimental-installed-profile-in-01002)
now adds bounded persistence and a local host, without certificates or settlement.
Root matching remains provisional, not the provider deletion key. After the
contract selects identity and effect bounds, qualify the effect-capable transition:
application authorization/reservation → bound-uploader issuance → one object
owner plus known first reference and possible exposure → irreversible Closing.
For the observed protocol, registration happens **inside issuance before reply**,
not after acquiring a provider certificate. An additional use of the same object
joins its reference owner; another upload ID cannot independently gain deletion
rights or bypass uncertain authority. The root-only endpoint must have an explicit
unambiguous grant-resolution rule before it is mounted.

Use the existing reference component in that production owner. Do not add a
generic provider trait, fake certificate acquisition service or second state
implementation to make a substitute test pass. Keep the present API experimental
and defer provider identity/persistence types until the questions above close.

| Qualification boundary | Smallest useful witness |
| --- | --- |
| Local registration | Wrong caller, expired/revoked grant and conflicting declaration leave state unchanged; registration/reference/accounting/exposure commit together; overlapping upload identities cannot delete another live use |
| Installed standalone endpoint | Two signed callers exercise the actual method and verified IC reply; repeated issuance refuses; a lost reply is inspected by its original identity; real stable reopening preserves it |
| Client/SDK recovery | Recover an original usable proof without new issuance, or return explicitly blocked; interrupt tree/chunk replies and demonstrate only provider-qualified replay; reject corrupt, truncated and wrong-length reads against the original declaration |
| Provider contract | Fresh supported enrollment, immutable/exclusive scope, malicious declaration rejection, final release racing old authority/delayed chunks, and attributable deletion/charge evidence |

`make test-signed` now covers signed application/uploader calls to the local host,
authenticated responses, original-upload inspection after discarding a registration
reply and refusal of repeated registration. It exercises the existing experimental
transition only: it neither issues nor recovers provider authority. The installed
standalone row therefore remains partial, alongside the existing upgrade witness.

Local and installed tests may use controlled gateway responses, clearly labelled
as substitutes; those cannot establish the last row. A live trial needs separate
effect authorization and a concrete bounded plan after the supported arrangement
is known. No live trial or provider message is initiated by this review.

[trial]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/docs/evidence/caffeine-probes/deployed/2026-11-06-trial-v073-two-users-01/summary.json
[funding]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/docs/evidence/caffeine-probes/deployed/2026-11-06-trial-v073-provider-01/summary.json
[gc-readback]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/docs/evidence/caffeine-probes/deployed/2026-11-05-trial-v069-gc-readback-01/summary.json
[gc-discovery]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/docs/evidence/caffeine-probes/local/2026-10-22-gc-contract-discovery-01/summary.md
[gc-contract-followup]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/docs/evidence/caffeine-probes/local/2026-10-22-gc-credit-contract-02/summary.md
[dfinity-example]: https://github.com/dfinity/immutable-object-storage-example/blob/ef29e8a6e8063c6fe654cac53a3497cab585fefa/README.md
[dfinity-storage]: https://github.com/dfinity/immutable-object-storage-example/blob/ef29e8a6e8063c6fe654cac53a3497cab585fefa/rust-backend/src/storage.rs
[sdk]: https://github.com/caffeinelabs/skills/blob/59b9b29a4fad3828677c8b80ead0e06fdb40987e/packages/object-storage/frontend/src/StorageClient.ts
[sdk-api]: https://github.com/caffeinelabs/skills/blob/59b9b29a4fad3828677c8b80ead0e06fdb40987e/packages/object-storage/frontend/dist/StorageClient.d.ts
[mixin]: https://github.com/caffeinelabs/skills/blob/59b9b29a4fad3828677c8b80ead0e06fdb40987e/packages/object-storage/backend/src/Mixin.mo
[storage]: https://github.com/caffeinelabs/skills/blob/59b9b29a4fad3828677c8b80ead0e06fdb40987e/packages/object-storage/backend/src/Storage.mo
[hosting]: https://help.caffeine.ai/hc/en-us/articles/46899843980692-GitHub-Integration-Overview
[billing]: https://help.caffeine.ai/hc/en-us/articles/49362898986644-File-Storage-Costs
[troubleshooting]: https://help.caffeine.ai/hc/en-us/articles/46899784111380-File-Storage-Troubleshooting
[gc-issue]: https://github.com/caffeinelabs/skills/issues/16
[rabbit-storage]: https://docs.rabbithole.app/how-it-works/storage/blob-storage
[rabbit-account]: https://github.com/rabbithole-app/v2/blob/baa4d86314822711735cc9860220c109210b1ce9/apps/backend/src/BlobStorage/CashierAccount.mo
[issuer]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage/src/ops/service/uploads/certificate/mod.rs
[issuer-tests]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage/src/ops/service/uploads/tests/certificate_boundary/mod.rs
[manifest]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-contracts/src/identity/caffeine/manifest/mod.rs
[manifest-tests]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-contracts/src/identity/caffeine/manifest/tests/mod.rs
[patch]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/clients/browser/patches/README.md
[certificate-client]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/clients/browser/certificate.js
[gc]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/docs/provider/gateway-gc-contract.md
[legacy-hasher]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-contracts/src/identity/caffeine/mod.rs
[legacy-metadata]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-contracts/src/identity/caffeine/metadata/mod.rs
[legacy-verifier]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-contracts/src/identity/caffeine/verification/mod.rs
[legacy-vectors]: https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/crates/ic-blob-storage-contracts/tests/fixtures/caffeine-hashing/vectors.json
