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
issuing host must authorize one immutable declaration before returning the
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

The November rewrite experiment funded its payer, created its owner, consumed
the enrollment probe and removed the temporary relationship. Preserve those
records. The active staging investigation follows the certificate’s project
owner through [Cashier diagnosis](../operations/storage-inspection.md#gateway-403-for-a-missing-project-account).
The [current handoff](../status/current.md) owns the next action.

The [legacy discovery][gc-discovery] and [contract follow-up][gc-contract-followup]
identified helper behavior. Gateway enforcement and charge closure remain open.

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

Each live plan must identify the authorized account and scope, exact objects and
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

The reviewed [SDK 1.1.2 archive](https://registry.npmjs.org/@caffeineai/object-storage/-/object-storage-1.1.2.tgz)
exposes `putFile` and `getDirectURL`. Its upload path obtains new authority,
retries PUTs and uses concurrent workers. Its public API cannot accept a
recovered certificate or disable retries per client. Completion returns the
root without a provider-signed receipt. [SDK declarations][sdk-api]

Blob’s [browser client](../../clients/browser/README.md) prepares one immutable
declaration, accepts the authenticated original proof, claims the transfer
durably and sends serial PUTs. The [reference application](reference-application.md#transfer-and-verified-read-composition)
keeps the draft unpublished after ambiguous transfer and supports a separate
verified read before publication.

The CLI retains the original signed ingress before dispatch. Preparing,
dispatching and recovering a certificate have distinct commands. A dispatch
marker prevents a second invocation. The underlying transport may resend the
same signed packet. Recovering the original authenticated reply after release
can recover proof but cannot reopen the object or establish provider acceptance.
Preserve earlier claims with the CLI that prepared them.
[Certificate custody procedure](../operations/storage-inspection.md#prepare-and-dispatch-an-original-certificate-request)

The [legacy certificate client][certificate-client] established original-request
custody. The [legacy SDK patch][patch] supplied transfer controls. The rewrite
retains those requirements in its own client and custody adapters.

### Authority lifetime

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

The installed regression signs its original request with a 120-second ingress
window, completes it once, releases the final reference and records acknowledgment.
It preserves an authenticated pre-expiry certificate, advances the simulator past
the original expiry, executes certification rounds and runs a fresh recovery CLI.
Platform's bounded historical verifier authenticates a **later certificate time
strictly after the original ingress expiry**, with the same request ID and exact
reply. Original packet bytes and Blob accounting remain unchanged: zero live bytes,
one unresolved declared byte. No new certificate-issuance request is submitted in
this recovery step. The first clock-only fixture failed the time-window assertion;
explicit rounds were required before asserting a newly certified state.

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
| SDK patch, funding and restoration machinery | Do not carry over. The owned browser client supplies transfer controls. Funding stays with the project, and restore remains outside the supported maintenance path. Old installations keep their original recovery tools |

The initial review carried over no code. The subsequent local integrity checks below
selectively adapt first-party hashing and manifest checks; they adopt no legacy
service state or recovery records.

## Implemented local read verification

[RootVerifier](../../crates/ic-blob-storage/src/caffeine/mod.rs) implements the
reviewed SDK 1.1.2 tree computation for sequential comparison with a trusted
declaration. The [owned browser client](../../clients/browser/README.md)
handles preparation and HTTP transfer.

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

## Implemented local manifest preflight

The service calls [check_manifest](../../crates/ic-blob-storage/src/caffeine/manifest.rs)
to check a bounded declaration before authorization.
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
read integrity.

Four additional owner-local tests adapt [legacy failure cases][manifest-tests]
and check frozen SDK leaf/root observations. They cover full/partial and uneven
trees, reordered/corrupted/replaced leaves, metadata substitution, budget/count
refusal and a consistent manifest with a false length. An `abc` leaf also matches
declarations of one, four or 1 MiB of content: its hash does not authenticate any
of those lengths. Checking actual bytes rejects the false declaration. Success
therefore cannot justify a conservative exposure bound or issuance by itself;
provider byte enforcement remains a D0 gate. No live provider claim follows.

## Integration and acceptance

An embedding host can mount the [Caffeine certificate adapter](../../crates/ic-blob-storage/README.md#embedding-the-caffeine-upload-update).
It must bind the captured caller to the original grant and commit registration,
the first reference and declared exposure before returning the certificate.
The standalone product exposes local Wire methods. Installed qualification uses
a separate issuer and controlled gateway responses.

A supported provider journey still needs an identified account and namespace,
usable proof recovery, enforced bounds, verified upload/readback and attributable
deletion and charge evidence. The [qualification sequence](#qualification-sequence-and-stopping-points)
describes the witnesses. The [current handoff](../status/current.md) records
the live observations and custody limits.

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
