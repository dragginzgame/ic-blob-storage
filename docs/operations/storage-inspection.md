# Storage inspection

The `blob` binary from `ic-blob-storage-cli` inspects a selected Blob installation,
reference application or Caffeine account. It does not enumerate an entire network
or discover all installations for a principal.
Run `make blob` from the repository root after `make install-tools`. It builds and
installs the development executable using Cargo's standard installer, normally
at `~/.cargo/bin/blob`, so the examples below use `blob` directly. Run `make blob`
again to update it from this checkout, including unreleased source changes.
Cargo refuses a conflicting executable owned by another package.

Rustup normally puts Cargo's bin directory on PATH. Cargo honors
`CARGO_INSTALL_ROOT`, `install.root` and `CARGO_HOME` overrides and warns if its
selected bin directory is missing from PATH. For the default location, add
`export PATH="$HOME/.cargo/bin:$PATH"` to your shell configuration if needed.
`make build-cli` remains build-only and produces the local artifact for qualification;
tests and CI do not install into your user bin directory.

## Find a command

Start with `blob --help`, then use a group's help for its operations:

| Command | Purpose |
| --- | --- |
| `blob overview` | Inspect one uploader in a Blob installation |
| `blob app catalog` / `draft` | Inspect the signing user's reference-application records |
| `blob app prepare-installation` | Prepare paired fresh-install inputs offline |
| `blob app prepare-install` / `inspect-install` | Sign one fresh install offline / verify its retained bytes and selected inputs |
| `blob app dispatch-install` / `observe-install` | Submit the retained install once / recover its original outcome and check current module/controller |
| `blob provider inspect` | Inspect one Caffeine account |
| `blob provider prepare-enrollment` | Prepare an offline enrollment proposal |
| `blob certificate --help` | Prepare, dispatch once, then recover the original certificate request |
| `blob transfer claim` | Authenticate proof and claim one transfer offline |
| `blob maintenance --help` | Advanced host inspection and upgrade operations |

Use `--help` after an operation for its required inputs. Recover existing
certificate and transfer claims with the CLI that prepared them.

## One uploader in a Blob installation

```sh
blob overview \
  --url https://icp-api.io --canister "$BLOB_CANISTER" \
  --principal "$UPLOADER" --identity "$APPLICATION_PEM"
```

`--principal` selects the uploader bound to historical grants. The signer must be
the installation's configured **application authority**. Manager, controller and
uploader status alone do not grant this inventory permission. If that authority
is an application canister, the application must expose its own authorized
inspection path; a native CLI cannot sign as a canister. No such forwarding
endpoint is added to the reference application or Canic by this command.

The report contains distinct associated roots, matching upload IDs, declared bytes,
original upload ownership, local retention and all application reference IDs/states
for each selected root. It includes reserved, cancelled/expired and closing history.
References belong to the application; association with an uploader is not personal
ownership. Shared roots can appear in several uploaders' reports. Each report counts
a root once, but reports must not be summed across uploaders.

Reserved, live and unresolved bytes are separate declared counters, not quantities
to add as total physical storage. Final release removes live bytes and preserves
unresolved bytes. Local registration is not evidence of a stored file. Filenames,
catalog publication and verified provider availability are outside this inventory.

The library derives the view from its existing records; it writes no index or new
ledger. The standalone service returns its entire bounded history (at most 64 uploads
and 64 reference names) in one observation. There is no cursor or partial-success
mode. Older hosts without the appended Wire inspection variant reject the command;
the CLI does not guess an inventory. No durable format change or migration is needed.

## Your reference-application catalog and drafts

For a new local application, the [installation-input guide](../design/reference-application.md#prepare-fresh-installation-inputs)
describes offline preparation. Preparation performs no installation or inspection.

Use the reference application's canister ID and the owning user's key:

```sh
blob app catalog \
  --url https://icp-api.io --canister "$APPLICATION_CANISTER" \
  --identity "$USER_PEM"

blob app draft \
  --url https://icp-api.io --canister "$APPLICATION_CANISTER" \
  --identity "$USER_PEM" --id "$DRAFT_ID"
```

For an owned local replica, use its loopback `--url` and supply the independently
trusted `--root-key` DER file and `--root-subnet` principal. The CLI never fetches a replacement trust root.
`catalog` lists only this user's Published drafts; `draft` inspects the original
nonzero ID, including Draft, Cancelled and Cleaned records. An empty catalog says
nothing about unpublished drafts, provider storage or other users. Knowledge of
another user's ID does not grant access, even if both users are allowed by the app.
Unknown and denied requests fail without printing a partial report.

The report shows the saved asset name, original root, declared length, first
reference ID and current application disposition. Asset names are escaped for
terminal display. `Cancelled` means cleanup remains pending; `Cleaned` means the
application finished reference cleanup or established that the exact grant expired
without admission. Neither status proves provider deletion or billing settlement.

These are signed queries with reply-signature verification, not consensus-certified
observations or current Blob liveness checks. There is no fallback to another
principal, host or endpoint, and no create, publication, cancellation or provider
effect. The CLI directly reuses the reference application's existing protocol
types; no new endpoint or catalog ledger is added. It cannot sign as an application
canister to provide `blob overview`'s application-wide inventory.

## One Caffeine account or owner

```sh
blob provider inspect \
  --url https://icp-api.io --cashier 72ch2-fiaaa-aaaar-qbsvq-cai \
  --principal "$ACCOUNT_PRINCIPAL" --identity "$AUTHORIZED_PEM"
```

This calls only `account_info_get_v1`. It checks the returned account principal and
required storage fields, and displays Caffeine's reported blob count/bytes, chunk
count/bytes, cycle balance and last-charge timestamp. These gauges are provider
reports, not an independently verified file inventory or final bill. The method
does not return individual roots, filenames or URLs. A payer may fund separate owner
accounts; this command does not aggregate their storage into the payer's totals.

Without `--identity`, the query is anonymous. On 2026-11-15, the new CLI's anonymous
query for our funded payer returned `NotAuthorized`; no storage totals were obtained.
Use an identity the provider permits for the account. The CLI accepts an existing
Ed25519 PKCS#8 PEM; it does not export keys from a named `icp` wallet. Do not export
the local `canic-mainnet` key merely to use this command. Named-wallet integration
is outside this first inspection slice.

Missing accounts, authorization refusal, wrong returned principals, malformed or
oversized replies and transport failures exit unsuccessfully. None becomes zero
storage. The adapter uses Platform's bounded external Candid codec; owned Blob
endpoints continue to use Wire.

Both query commands verify IC query signatures using the built-in mainnet root,
or an explicitly supplied `--root-key trusted-root.der --root-subnet ROOT_SUBNET`. Loopback HTTP requires
that key, obtained from your owned simulator; neither command fetches a new trust
root from its endpoint. Queries have a 30-second deadline. They are observations,
not consensus-certified state receipts or permission for a subsequent mutation.

### Gateway 403 for a missing project account

Start with the owner canister bound to the original upload certificate. Compare
that issuer with the owner named by the gateway. Preserve the raw tree response
(status, headers, and body), time, gateway, owner, project namespace, original
request/proof reference and root in the application's existing custody. A mismatch
requires resolving the original identity before checking or funding an account.
On December 3, 2026, Toko staging obtained a project certificate for `abc`.
Tree admission returned HTTP 403 with “Owner does not have an account with the
cashier”; the trial stopped before byte storage or GET verification. A later
external CLI lookup returned `NotAuthorized(ErrorDetail)`, leaving the current
account state unknown. [Staging report and follow-up](https://github.com/dragginzgame/ic-blob-storage/issues/15)

Select the Cashier explicitly in trusted project configuration for the intended
IC network and provider. The recorded mainnet Cashier is
`72ch2-fiaaa-aaaar-qbsvq-cai`. Verify its identity and selected ABI independently
before use. Treat a gateway error or client field as diagnostic input only.
[Recorded Cashier interface](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/caffeine-contract-review.md#independent-qualification--2026-11-15)

For the project balance, the project canister can expose an update that reads
Cashier without mutating either account. The project checks the creator or
operator's permission and calls the configured Cashier from that update, with
the account set to its own canister principal. Use Platform Protocol 0.3.12's
`caffeine::AccountRequest::encode` for `account_info_get_v1` and
`caffeine::decode_account` with explicit reply limits. Require
`account_owner_id` to match the project before showing the `cycle_balance` as
a signed integer alongside the observation time. The external CLI can inspect
an account with a provider-authorized identity. Calling as the project canister
requires the consuming host's project operation.
The project-origin read still needs a successful observation for that project.

| Observation | Interpretation |
| --- | --- |
| The gateway names the certificate owner in the missing-account 403 | Tree admission was refused at that time. |
| Owner-origin Cashier lookup returns `AccountNotFound` | Cashier reported the selected account absent at read time. |
| Cashier returns a valid account for the exact owner | The signed balance is observed owner credit or debt. A zero balance still describes an existing account. |
| Cashier returns a budget for the exact owner and gateway | This is a separate gateway-specific observation. The observed value establishes neither tree admission nor a spending limit. |
| `NotAuthorized`, transport failure, malformed reply, or owner mismatch | Current account state is unknown. Keep the typed error or failure evidence. |

Blob's CLI and the selected Platform codec expose account info, including its
balance, but no owner-origin wrapper or per-gateway budget projection. The
[retained Cashier DID](https://github.com/dragginzgame/ic-blob-storage-legacy/blob/25bed1352f3d2b9659f0d2583f50fa9af859ea84/docs/evidence/caffeine-cashier.did#L265)
records `budget_get_v1` with `{ owner_id; gateway_id : opt GatewayId }`.
Where the provider permits that read, select the actual gateway explicitly.
Leave the gateway budget unknown if that specific observation is unavailable.

#### One authorized payment from the project

Toko selected self-funding. The project registry supplies opening canister
cycles. The creator authorizes each later payment from the project's available
cycles. The consumer checks that authority, chooses the positive attachment
and local execution reserve, and confirms the reserve still holds before
dispatch. There is no recurring registry payment, payer link, or refill timer
in this flow. [Maintainer decision](https://github.com/dragginzgame/ic-blob-storage/issues/15#issuecomment-7371812448)

For the historical Classic call shape, the project calls `account_top_up_v1`
as itself, attaching exactly the approved cycles. Use
`caffeine::encode_top_up(Some(&args), maximum_bytes)` with
`TopUpArgs { account: Some(project_principal), target_balance: None }`.
Derive `project_principal` from the canister's own identity. Keep the outer
option and supply no caller-selected payee. This is the historical one-time
attachment profile. An explicit `target_balance` requests a provider balance
target and is outside this authorization. The account's separate persisted
target setting can affect refill behavior. A null account setting selects the
provider default according to the retained CLI evidence. Neither field bounds
lifetime spending. This procedure leaves account settings as they were.
[Classic call evidence](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/caffeine-contract-review.md#canic-legacy-protocol-evidence--2026-11-15)
· [Target-setting evidence](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/caffeine-contract-review.md#published-cli-contract-findings-and-bounded-link-experiment--2026-11-15)

Durably record the one approved attempt before dispatch, including the project,
Cashier, exact encoded arguments, attachment and attempt identity. Retain the
original result and any cycles-refunded observation available to the project.
Use bounded `caffeine::decode_top_up_result` and keep a typed provider refusal
distinct from transport or decoding failure. An opaque `Ok` acknowledges the
call. Read the same owner's account separately to observe credit. After a lost
reply, recover the original attempt's retained result if possible. Otherwise
preserve the receipt and keep further payments blocked as described under
[lost top-up replies](#lost-top-up-replies).

Classic supplies historical evidence for the project-origin call with attached
cycles. The rewrite's pilot exercised a separate payer link. The link itself
allocated 1B cycles to the owner before the zero-attachment project call
returned `TopUpWithoutCycles`. Removal left the credit in place. The two paths
provide no universal minimum, lifetime spending cap or successful upload
admission. Payer selection, payment size, reserve, and any later attempt require
the consuming application or operator's decision.
[Supplier pilot](https://github.com/dragginzgame/ic-blob-storage/blob/5338dfed9f686c07833cffa09ceee8b8952e7365/docs/design/caffeine-contract-review.md#link-allocation-and-owner-call-witness--2026-11-15)

#### Lost top-up replies

On 2026-12-05 an anonymous mainnet read of `candid:service` for Cashier
`72ch2-fiaaa-aaaar-qbsvq-cai` matched the [recorded interface](../design/caffeine-observation.json)
byte for byte (SHA-256 `89e04a26cbdc51a7083e3eb11e20c70a04a3e8c97d796a179ec6b8abf5da0843`).
`account_top_up_v1` accepts an optional account and target. The cycles travel
with the call. Its success reply contains a balance and message. Project's
payment sequence stays local. The interface exposes neither a caller-supplied
idempotency key nor a lookup for the original call.

`payment_account_audit_log_get_v1` is a query. For account inspection, select
the explicit account, an optional event filter and a bounded page size. Start
with an empty cursor and pass back the returned cursor with the same filter
while `has_more` is true. The provider's retained `icfs` documentation describes
owner or admin access to a specific account, admin access across accounts,
and audit access for read-only delegates. The November trial observed the
payer reading its own log. Delegate access and a read initiated by the Project
canister remain unqualified. The CLI describes a **180-day audit retention
window** for historical entries. Availability and completeness across that
window have not been verified on the deployment. The provider's public billing
guide covers the app operator's billing-period export separately.
[CLI artifact identity and payer evidence](../design/caffeine-observation.json) ·
[Caffeine billing guide](https://help.caffeine.ai/hc/en-us/articles/46899814512660-Understanding-Your-Balance)

The CSV includes a provider sequence, timestamp, event type, account,
counterparty, deltas, balances and success/error fields. The sequence resumes
the log and has no documented binding to Project's payment sequence. The CLI
describes `TopUp` as cycles sent to a canister and uses it as the default for
older entries without an event type. A matching row cannot establish acceptance
of an attached-cycle self-payment. An empty or expired page, an access error
or a row showing failure cannot establish refusal of that particular call.

**Equal-payment rehearsal.** A disposable fixture used two local sequences,
41 and 42, with the same Project, Cashier, encoded arguments and 1B attachment.
It included a separate 1B allocation modeled on retained payer row 1416836
(`RelationshipAdd`, 1B payer debit and 1B counterparty balance). The fixture
even granted the observer a successful incoming credit row for the payment.

| Fixture history, starting at zero | Visible events in order | Closing credit |
| --- | --- | --- |
| 41 credited, reply lost. 42 never submitted. | Relationship allocation +1B, Project payment +1B | 2B |
| 41 never submitted. 42 credited, reply lost. | Relationship allocation +1B, Project payment +1B | 2B |

Swapping the credited sequence preserved every observed value. Identical
provider row numbers and timestamps are possible in both histories. Even
with the unrelated allocation identified, either local receipt could own
the remaining credit. This fixture assumes two candidate attempts to test
attribution. Project must continue to block a second dispatch while the first
is pending.

Only evidence bound to the original attempt can settle it. Examples are its
retained Cashier success reply, a definitive pre-dispatch failure, or its
original refusal with the full attached amount observed refunded. Preserve
ambiguous callbacks and partial refunds for investigation. Keep the block
across retries and upgrades when the original evidence is missing. Any future
payment requires fresh creator authorization.

[BlobStorage #17](https://github.com/dragginzgame/ic-blob-storage/issues/17)
records the investigation. The [current handoff](../status/current.md#open-boundaries)
tracks the outstanding provider request for a caller-chosen idempotency key
or recoverable receipt. The paying canister needs to look up the result after
a lost reply using an identifier known **before** dispatch, with the payer,
recipient, amount and credited or definitively refused outcome bound to it.
The provider also needs to specify lookup permissions and retention.
[Toko #214](https://github.com/dragginzgame/toko/issues/214) owns the durable
Project receipt and the decision to release its pending-payment block.

#### Evidence for a funded trial

A separately authorized trial should retain an owner-matched Cashier
observation and use the same project as both certificate issuer and gateway
owner. Keep the original grant and declaration, successful tree admission,
completed byte transfer, and a GET for that owner and root verified against
the original root, length, and metadata. Record the time and raw gateway
outcomes for each step. This witnesses admission, transfer and readability for
that trial. A catalogue that requires provider confirmation still needs the
separate completion and recovery evidence.
[Catalogue completion criteria](../design/caffeine-contract-review.md#catalogue-completion-and-recovery)
· [Blob #6](https://github.com/dragginzgame/ic-blob-storage/issues/6)

## Prepare and dispatch an original certificate request

These experimental commands target the root-only issuer profile in the local
qualification host. The product standalone host does not export it. Authorize the
exact root through the application first; preparation itself makes no network call
and establishes no grant, enrollment or provider acceptance.

```sh
blob certificate prepare --url "$IC_API" --canister "$ORIGINAL_ISSUER" \
  --uploader "$UPLOADER" --identity "$UPLOADER_PEM" --root "$ORIGINAL_SHA256_ROOT" \
  --custody "$CERTIFICATE_CUSTODY"

blob certificate dispatch --url "$IC_API" --canister "$ORIGINAL_ISSUER" \
  --uploader "$UPLOADER" --identity "$UPLOADER_PEM" --root "$ORIGINAL_SHA256_ROOT" \
  --custody "$CERTIFICATE_CUSTODY" --checkout "$BLOB_CHECKOUT"
```

Supply `--root-key trusted-root.der --root-subnet ROOT_SUBNET` to both commands for the owned local simulator.
All operators/uploaders must use one trusted custody root. Below it, the trusted
network-key hash, issuer and canonical content root select one permanent claim;
changing uploader, URL or request filename does not create another lifetime.
Use a physical custody path without `..` or symlink components; Host FS rejects
those paths before parent creation. Existing parent permissions remain operator-owned.
Preparation signs a 120-second ingress and durably retains a bounded Postcard
intent and exact CBOR packet before dispatch. The intent starts with
`blob-certificate` and version byte `0x01`. Dispatch and transfer claim refuse
earlier intents. Preserve the original CLI and files for retained requests.
Preparation prints the request path for recovery. Any existing claim, including
partial preparation, refuses replacement.
There is no reset, expiry renewal or automatic cleanup. Preserve stranded custody.

The native CLI uses Host FS/Artifacts 0.80.1. Request records and dispatch markers
are published through a held parent directory with mode `0600`, create-only
visibility and confirmed synchronization. A stopped publication may retain
`.NAME.pending` beside its destination; preserve it, including if no destination
is visible. Existing stages refuse reuse. A known occupied destination refuses
before staging; a concurrent destination is still protected by create-only commit.
Visible-but-unconfirmed publication reports failure and never permits dispatch.
The same policy applies to maintenance and recovered-proof files. Existing record
names and Wire formats are unchanged. Ordinary operator input paths are resolved
once before bounded regular-file reads; custody reads instead use their held
directory without following child symlinks. These handles do not fence hostile
writers: operators must exclude concurrent namespace/content replacement.

Dispatch admits the checkout's tooling, original bindings/packet and remaining
ingress lifetime, then durably creates a private `dispatch.claim` before invoking
the Agent. Any existing marker, even empty, bars another invocation across CLI
processes. A timeout, rejection or lost reply does not release it. Use original
request recovery regardless of the dispatch exit status; success alone does not
establish a successful issuer reply.

**One dispatch invocation is not one HTTP attempt.** The selected Agent 0.49.3
disables TCP retries here but internally retries HTTP 429/503 up to six times,
using the same signed packet/request ID. No application retry or fresh signature
is issued. This IC ingress behavior must not be transferred to provider tree/chunk
PUTs, whose replay contract remains unqualified. Custody assumes trusted, preserved
filesystem state: changing custody roots, deleting claims or restoring old copies
can defeat local arbitration and is unsupported. A retained signature is private
authority, not something this command can revoke.

## Recover an original upload certificate

```sh
blob certificate recover \
  --url "$IC_API" --canister "$ORIGINAL_ISSUER" --uploader "$UPLOADER" \
  --identity "$UPLOADER_PEM" --root "$ORIGINAL_SHA256_ROOT" \
  --request original-request.cbor --output recovered-certificate.cbor
```

This experimental command requires an already retained signed ingress envelope
and independently trusted original issuer, uploader and canonical root. It accepts
the root-only `_immutableObjectStorageCreateCertificate` profile qualified locally;
the product standalone host does not yet export that endpoint. The caller supplying
the packet remains responsible for retaining it **before** any original submission.
Recovery never dispatches that packet; the separate commands above own preparation
and guarded dispatch. Existing externally retained original packets remain usable.

The Ed25519 identity must match the original uploader. Only a signed IC read-state
request is sent. The CLI derives the original request ID, verifies the current
IC certificate (including delegation and freshness), and requires its reply to
name `upload` and the expected root. Expired ingress is still inspectable while
the network retains its outcome. Pending, rejected, unknown or pruned outcomes
refuse without creating a certificate; none authorizes a fresh request.

Mainnet uses Platform's built-in root key. For a local simulator, supply an
independently obtained `--root-key trusted-root.der --root-subnet ROOT_SUBNET`; loopback HTTP requires it.
The command never fetches trust from the endpoint. Input is limited to 8 KiB,
decoded replies to 1 KiB and encoded certificates to 128 KiB, within the existing
2 MiB HTTP response budget and 45-second command deadline.

The certificate is Platform-encoded CBOR preserving the authenticated tree and
signature, not necessarily byte-identical network CBOR. Host FS publishes it
durably with create-new semantics and mode `0600` under trusted parent custody;
Host FS may create missing parent directories.
Existing files, including partial evidence, are never overwritten. On any output
failure preserve both the original request and any output; a failure after file
publication does not prove the file is absent. No client journal or recovery schema
is needed for recovery. Keep potentially usable authority private even after local final release.

Success authenticates a **historical reply**, not current retention or permission
to upload now. Caffeine acceptance of this recovered proof and the lifetime of its
authority remain unqualified. Local final release does not revoke an old certificate.
Neither does the original ingress deadline: a later certificate may authenticate
the same earlier reply. Certificate time is observation time, not an upload-expiry
promise; see the [lifetime witness](../design/caffeine-contract-review.md#authority-lifetime).

## Claim one transfer offline

After the original CLI preparation, dispatch and proof recovery:

```sh
blob transfer claim --url "$IC_API" --canister "$ORIGINAL_ISSUER" \
  --uploader "$UPLOADER" --identity "$UPLOADER_PEM" --root "$ORIGINAL_SHA256_ROOT" \
  --custody "$CERTIFICATE_CUSTODY" --certificate recovered-certificate.cbor \
  --certificate-sha256 "$FROZEN_PLAN_CERTIFICATE_SHA256" \
  --gateway "$SELECTED_GATEWAY_ORIGIN" --project "$SELECTED_PROJECT" --bucket "$SELECTED_BUCKET"
```

For loopback, also pass `--root-key "$TRUSTED_ROOT_DER" --root-subnet "$TRUSTED_ROOT_SUBNET"`. The certificate digest is
the `sha256:...` value from the [client's frozen plan](../../clients/browser/README.md#application-boundary),
not an independently reselected proof. This command makes **no network call**.
It checks original intent/packet/dispatch identity, authenticates the certificate
with Platform's Agent (including delegation and its freshness policy), and requires
the original request's certified `upload` reply to name the selected root.
The application must separately admit the current permission and provider binding.

The existing network/issuer/root custody directory exclusively owns a `transfer/`
child. Host FS creates it once, then durably publishes bounded `intent.wire` and
the exact private `certificate.cbor` before success. The transfer intent uses the
`blob-transfer` Postcard prefix and version byte `0x01` and binds the original
request, gateway, project, bucket and proof digest; root/uploader/trust are retained
by the parent intent. Partial publication leaves the claim consumed. Preserve it
after any failure or cancellation. An existing transfer directory bars replay
even if its intent is historical or missing. All consumers must use the same trusted
custody root. Deleting, replacing or rolling it back is outside this guarantee.

A native client's `claim(plan, signal)` callback returns true only after command
success. That admits one client attempt; it does not prove that a PUT occurred,
authenticate a gateway response, grant current application permission or establish
provider acceptance. This adds no transfer retry, reset, progress journal or
automatic certificate issuance. Browser-only callers need their own durable store.

## Offline enrollment proposal

```sh
blob provider prepare-enrollment \
  --url https://icp-api.io --cashier "$CASHIER" --ledger "$CYCLES_LEDGER" \
  --payer "$PAYER" --owner "$FRESH_EXISTING_OWNER" \
  --deposit-subaccount "$CASHIER_RETURNED_SUBACCOUNT_HEX" \
  --deposit-cycles 10000000000 --ledger-fee-cycles 100000000 \
  --max-debit-cycles 10100000000 --daily-limit "$PROPOSED_DAILY_LIMIT" \
  --expires-at-ns "$PROPOSED_EXPIRY_NS"
```

This prints a reviewable proposal to stdout without loading a signer, contacting
the network, signing a request or spending cycles. Values above illustrate the
deposit arithmetic, not permission to repeat the already completed funding witness.
The existing fresh owner, exact payer-specific deposit address, actual ledger fee,
daily-limit units and expiry must be independently checked. The proposal rejects
overflow or a deposit plus fee exceeding the selected debit bound.

The steps cover inspection, a possible deposit, acknowledgment/notification, a
proposed payer/owner relationship and owner/gateway inspection. They do not implement
those effects or establish enrollment readiness. Actual execution still requires
durable original-request custody under the [provider contract review](../design/caffeine-contract-review.md).
Owner creation, relationship effects, continuing charges and other fees are outside
the deposit bound. Generic wallet funding remains with the platform's operator tools.

## Qualification and legacy carryover

`make test-cli` checks retained certificate-request/reply bindings and independently encoded Cashier replies (including required
fields, wrong account, denied/missing account, malformed/oversized input), exact
integer preservation and offline debit bounds. `make test-local` checks uploader
filtering, application-only access, shared roots and historical release replay.
`make test-management` runs the actual CLI against an installed host with 64 upload
and reference names, 63 distinct roots, denied/empty views, untrusted-root refusal, no query writes and
closing history preserved through a drained upgrade. These are local witnesses;
they do not qualify Caffeine's accounting semantics or a live successful account read.
`make test-callbacks` also runs fresh CLI processes against the local issuer after
final release: recover from durable original-request bytes, refuse unavailable or
mismatched outcomes and an untrusted key, preserve partial/existing output, and
independently authenticate the saved certificate. With Node 24+, it also connects
the recovered proof to the actual `transfer claim` command and owned loopback PUTs:
corrupted proofs refuse, a complete read verifies against the original declaration,
and a fresh process cannot replay the transfer. Final release retains exposure.
This does not simulate power loss, browser deployment or provider acceptance.

Targeted legacy review at
[`25bed135`](https://github.com/dragginzgame/ic-blob-storage-legacy/tree/25bed1352f3d2b9659f0d2583f50fa9af859ea84)
covered the replicated account adapter and its source/owner/payer rejection tests
(`crates/ic-blob-storage/src/ops/caffeine/query/transport/replicated/account/`),
service upload-history projection, and CLI upload-history regression tests
(`crates/ic-blob-storage-cli/src/native/upload_history/tests/mod.rs`). Retained
lessons are explicit source/principal binding, bounded decoding, full-width IDs,
local-state labels and refusal rather than empty success. This implementation uses
the rewrite's existing grant/reference owner. The predecessor's paginated tenant
inventory, cursors, funding engine and recovery custody are not imported: this
host has one application and a finite 64-record history, and this CLI has no new
provider-effect path. No legacy source code was copied.
