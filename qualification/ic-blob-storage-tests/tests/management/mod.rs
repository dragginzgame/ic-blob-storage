//! Exercise the actual native command through signed ingress and a local IC HTTP gateway.

#![forbid(unsafe_code)]

mod lifecycle;
mod overview;
mod targets;

use ic_blob_storage::{
    caffeine::ManifestLimits,
    local::Limits,
    protocol::{Command, Installation},
};
use ic_blob_storage_tests::support_tests as support;
use ic_blob_storage_wire::RPC_LIMITS;
use ic_platform::native::Ed25519Identity;
use ic_platform_types::Principal;
use ic_testkit::pocket_ic::{CanisterId, PocketIcBuilder};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    process::Output,
};

// Public deterministic test seed [7; 32], used only in this disposable simulator.
const TEST_PEM: &str = "-----BEGIN PRIVATE KEY-----\nMC4CAQAwBQYDK2VwBCIEIAcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcHBwcH\n-----END PRIVATE KEY-----\n";

fn encode(input: &Installation) -> Vec<u8> {
    ic_blob_storage_wire::frame::encode(
        input,
        ic_wire::Encoding::Frame {
            method: ic_wire::method_id("blob_init"),
            direction: ic_wire::Direction::Request,
        },
        RPC_LIMITS,
    )
    .unwrap()
}

fn installation(manager: Principal) -> Installation {
    Installation {
        application: Principal::from_slice(&[1, 1]),
        manager,
        limits: Limits {
            manifest: ManifestLimits {
                max_content_bytes: 100.try_into().unwrap(),
                max_chunks: 1.try_into().unwrap(),
                max_headers: 1.try_into().unwrap(),
                max_header_bytes: 100.try_into().unwrap(),
            },
            uploads: 64.try_into().unwrap(),
            references: 64.try_into().unwrap(),
            logical_bytes: 100.try_into().unwrap(),
            exposure_bytes: 100.try_into().unwrap(),
        },
    }
}

fn command(
    directory: &Path,
    url: &str,
    canister: CanisterId,
    version: &str,
    operation: &str,
) -> tokio::process::Command {
    let mut command = tokio::process::Command::new(
        std::env::var_os("BLOB_CLI").expect("set BLOB_CLI to the built native artifact"),
    );
    command
        .arg("maintenance")
        .arg(operation)
        .arg("--url")
        .arg(url)
        .arg("--canister")
        .arg(canister.to_text())
        .arg("--identity")
        .arg(directory.join("manager.pem"))
        .arg("--root-key")
        .arg(directory.join("root.der"))
        .arg("--root-subnet")
        .arg(std::fs::read_to_string(directory.join("root-subnet.txt")).unwrap())
        .arg("--installation")
        .arg(directory.join("installation.wire"))
        .arg("--wasm")
        .arg(directory.join("host.wasm"))
        .arg("--state-version")
        .arg(version)
        .kill_on_drop(true);

    command
}

async fn inspect(directory: &Path, url: &str, canister: CanisterId, version: &str) -> Output {
    command(directory, url, canister, version, "inspect")
        .output()
        .await
        .unwrap()
}

fn succeeded(output: &Output) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn refused(output: &Output, reason: &str) {
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(reason),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[tokio::test]
async fn signed_management_preserves_target_custody_and_closed_admission() {
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/management-test")
        .join(std::process::id().to_string());
    std::fs::create_dir_all(&directory).unwrap();
    let directory = directory.canonicalize().unwrap();
    let wasm = std::fs::read(std::env::var_os("BLOB_WASM").expect("set BLOB_WASM")).unwrap();
    std::fs::write(directory.join("host.wasm"), &wasm).unwrap();
    std::fs::write(directory.join("manager.pem"), TEST_PEM).unwrap();
    let manager = CanisterId::from_slice(
        Ed25519Identity::from_pem(TEST_PEM, 4096)
            .unwrap()
            .principal()
            .as_slice(),
    );
    let input = installation(Principal::from_slice(manager.as_slice()));
    std::fs::write(directory.join("installation.wire"), encode(&input)).unwrap();
    let (server, mut owned) = support::instance(
        PocketIcBuilder::new()
            .with_nns_subnet()
            .with_application_subnet(),
        300,
    )
    .await;
    let canister = owned.client().create_canister().await;
    owned
        .client()
        .add_cycles(canister, 10_000_000_000_000)
        .await;
    owned
        .client()
        .install_canister(canister, wasm.clone(), encode(&input), None)
        .await;
    // Root comes from the fixture's owned server, never the command's HTTP endpoint.
    let root = owned.client().root_key().await.unwrap();
    std::fs::write(directory.join("root.der"), &root).unwrap();
    std::fs::write(
        directory.join("root-subnet.txt"),
        owned.client().topology().await.get_nns().unwrap().to_text(),
    )
    .unwrap();
    let url = owned.client_mut().make_live(None).await;
    let output = inspect(&directory, url.as_str(), canister, "1").await;
    succeeded(&output);
    assert!(support::stdout(&output).contains("attempt=0 active=true"));
    refused(
        &inspect(&directory, url.as_str(), canister, "3").await,
        "state format mismatch",
    );
    let different = Installation {
        application: Principal::from_slice(&[2, 1]),
        ..input
    };
    std::fs::write(directory.join("installation.wire"), encode(&different)).unwrap();
    refused(
        &inspect(&directory, url.as_str(), canister, "1").await,
        "configuration or state format mismatch",
    );
    std::fs::write(directory.join("installation.wire"), encode(&input)).unwrap();
    std::fs::write(directory.join("host.wasm"), b"not the admitted Wasm").unwrap();
    refused(
        &inspect(&directory, url.as_str(), canister, "1").await,
        "Wasm does not match",
    );
    std::fs::write(directory.join("host.wasm"), &wasm).unwrap();
    let wrong_root = include_bytes!("../../../../crates/ic-blob-storage-cli/src/mainnet-root.der");
    std::fs::write(directory.join("root.der"), wrong_root).unwrap();
    refused(
        &inspect(&directory, url.as_str(), canister, "1").await,
        "authentication failed",
    );
    std::fs::write(directory.join("root.der"), &root).unwrap();
    // Matching a known target/hash does not grant another identity management access.
    let foreign = owned.client().create_canister().await;
    owned.client().add_cycles(foreign, 10_000_000_000_000).await;
    owned
        .client()
        .install_canister(
            foreign,
            wasm.clone(),
            encode(&Installation {
                manager: input.application,
                ..input
            }),
            None,
        )
        .await;
    refused(
        &inspect(&directory, url.as_str(), foreign, "1").await,
        "host refused management inspection",
    );

    let journey = Journey {
        pic: owned.client(),
        url: url.as_str(),
        directory: &directory,
        canister,
        manager,
        checkout: Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .unwrap(),
        custody: directory.join("custody"),
        network: Sha256::digest(&root)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect(),
    };
    let drain = journey.claim_and_dispatch_drain(foreign).await;
    let stranded = journey.check_interrupted_drain(&drain, wasm, &input).await;
    let stop = journey.stop_current_attempt(stranded).await;
    let upgrade = journey.upgrade_after_stop(&stop).await;
    let start = journey.start_after_upgrade(&stop, &upgrade).await;
    journey.activate_after_start(&stop, &upgrade, &start).await;
    journey.check_rejected_upgrade().await;
    support::close(server, owned).await;
}

struct Journey<'a> {
    pic: &'a ic_testkit::pocket_ic::nonblocking::PocketIc,
    url: &'a str,
    directory: &'a Path,
    canister: CanisterId,
    manager: CanisterId,
    checkout: PathBuf,
    custody: PathBuf,
    network: String,
}

// The unused request has the same arguments and its own original request ID.
struct Claims {
    acknowledged: PathBuf,
    unused: PathBuf,
}

impl Journey<'_> {
    fn dispatch_args(&self) -> [&std::ffi::OsStr; 4] {
        [
            "--custody".as_ref(),
            self.custody.as_os_str(),
            "--checkout".as_ref(),
            self.checkout.as_os_str(),
        ]
    }

    fn command(&self, operation: &str) -> tokio::process::Command {
        command(self.directory, self.url, self.canister, "1", operation)
    }

    fn upgrade_command(
        &self,
        operation: &str,
        record: &Path,
        stop: &Path,
    ) -> tokio::process::Command {
        let mut cmd = self.command(operation);
        cmd.arg("--record")
            .arg(record)
            .arg("--stop-record")
            .arg(stop)
            .arg("--next-wasm")
            .arg(self.directory.join("next.wasm"));
        cmd
    }

    fn start_command(
        &self,
        operation: &str,
        record: &Path,
        upgrade: &Path,
        stop: &Path,
    ) -> tokio::process::Command {
        let mut cmd = self.upgrade_command(operation, record, stop);
        cmd.arg("--upgrade-record").arg(upgrade);
        cmd
    }

    fn target_directory(&self) -> PathBuf {
        self.custody
            .join(&self.network)
            .join(self.canister.to_text())
    }

    async fn claim_and_dispatch_drain(&self, foreign: CanisterId) -> PathBuf {
        let claim = self.directory.join("drain-1");
        let output = self
            .command("prepare-drain")
            .arg("--record")
            .arg(&claim)
            .args(["--attempt", "1"])
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("NOT submitted"));
        let packet = std::fs::read(claim.join("request.cbor")).unwrap();
        let intent = std::fs::read(claim.join("intent.wire")).unwrap();
        refused(
            &self
                .command("prepare-drain")
                .arg("--record")
                .arg(&claim)
                .args(["--attempt", "1"])
                .output()
                .await
                .unwrap(),
            "cannot claim management directory",
        );
        let partial = self.directory.join("partial-drain");
        std::fs::create_dir(&partial).unwrap();
        refused(
            &self
                .command("prepare-drain")
                .arg("--record")
                .arg(&partial)
                .args(["--attempt", "1"])
                .output()
                .await
                .unwrap(),
            "cannot claim management directory",
        );
        assert!(std::fs::read_dir(&partial).unwrap().next().is_none());
        refused(
            &self
                .command("observe-drain")
                .arg("--record")
                .arg(&partial)
                .output()
                .await
                .unwrap(),
            "missing file",
        );
        assert!(std::fs::read_dir(&partial).unwrap().next().is_none());
        refused(
            &self
                .command("observe-drain")
                .arg("--record")
                .arg(&claim)
                .output()
                .await
                .unwrap(),
            "outcome unavailable",
        );
        refused(
            &command(self.directory, self.url, foreign, "1", "observe-drain")
                .arg("--record")
                .arg(&claim)
                .output()
                .await
                .unwrap(),
            "claim binding mismatch",
        );
        let mut corrupt = packet.clone();
        corrupt.push(0);
        std::fs::write(claim.join("request.cbor"), corrupt).unwrap();
        refused(
            &self
                .command("observe-drain")
                .arg("--record")
                .arg(&claim)
                .output()
                .await
                .unwrap(),
            "claim binding mismatch",
        );
        std::fs::write(claim.join("request.cbor"), &packet).unwrap();
        let intent_path = claim.join("intent.wire");
        let payload = intent.strip_prefix(b"blob-management\x01").unwrap();
        let previous = [&[3], payload].concat();
        std::fs::write(&intent_path, &previous).unwrap();
        refused(
            &self
                .command("dispatch-drain")
                .arg("--record")
                .arg(&claim)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "invalid management intent",
        );
        assert_eq!(std::fs::read(&intent_path).unwrap(), previous);
        assert_eq!(std::fs::read(claim.join("request.cbor")).unwrap(), packet);
        assert!(!self.custody.exists());
        std::fs::write(&intent_path, &intent).unwrap();
        let bad_checkout = self.directory.join("bad-checkout");
        std::fs::create_dir(&bad_checkout).unwrap();
        std::fs::write(
            bad_checkout.join(".toko-tooling.snapshot"),
            b"wrong snapshot",
        )
        .unwrap();
        refused(
            &self
                .command("dispatch-drain")
                .arg("--record")
                .arg(&claim)
                .arg("--custody")
                .arg(&self.custody)
                .arg("--checkout")
                .arg(&bad_checkout)
                .output()
                .await
                .unwrap(),
            "snapshot differs",
        );
        assert!(!self.custody.exists());
        std::fs::copy(
            self.checkout.join(".toko-tooling.snapshot"),
            bad_checkout.join(".toko-tooling.snapshot"),
        )
        .unwrap();
        std::fs::write(
            bad_checkout.join("Makefile"),
            "toko-tooling-check:\n\t@false\n",
        )
        .unwrap();
        refused(
            &self
                .command("dispatch-drain")
                .arg("--record")
                .arg(&claim)
                .arg("--custody")
                .arg(&self.custody)
                .arg("--checkout")
                .arg(&bad_checkout)
                .output()
                .await
                .unwrap(),
            "tooling admission refused",
        );
        assert!(!self.custody.exists());
        std::fs::create_dir_all(self.target_directory()).unwrap();
        let held = ic_host_fs::Directory::open(&self.target_directory(), 0)
            .unwrap()
            .unwrap();
        let lock = held
            .lock(
                "manager.lock".as_ref(),
                0o600,
                ic_host_fs::FilePolicy {
                    forbidden: 0o077,
                    single_link: true,
                },
            )
            .unwrap();
        refused(
            &self
                .command("dispatch-drain")
                .arg("--record")
                .arg(&claim)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already locked",
        );
        assert!(!self.target_directory().join("attempt-1.claim").exists());
        drop(lock);
        // Two real processes compete: exactly one may claim dispatch. A separate
        // process then observes the original outcome without relying on its stdout.
        let mut first = self.command("dispatch-drain");
        first.arg("--record").arg(&claim).args(self.dispatch_args());
        let mut second = self.command("dispatch-drain");
        second
            .arg("--record")
            .arg(&claim)
            .args(self.dispatch_args());
        let (first, second) = tokio::join!(first.output(), second.output());
        let outputs = [first.unwrap(), second.unwrap()];
        assert_eq!(
            outputs.iter().filter(|out| out.status.success()).count(),
            1,
            "{outputs:?}"
        );
        let denied = outputs.iter().find(|out| !out.status.success()).unwrap();
        let reason = String::from_utf8_lossy(&denied.stderr);
        assert!(
            reason.contains("already locked") || reason.contains("already claimed"),
            "{reason}"
        );
        let content = ic_platform::ingress::decode_envelope(&packet, 16 * 1024)
            .unwrap()
            .value
            .content;
        let original_id = content.request_id().unwrap();
        let marker = std::fs::read(self.target_directory().join("attempt-1.claim")).unwrap();
        assert_eq!(marker, original_id.to_vec());
        refused(
            &self
                .command("dispatch-drain")
                .arg("--record")
                .arg(&claim)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already claimed",
        );
        let output = self
            .command("observe-drain")
            .arg("--record")
            .arg(&claim)
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("Original drain acknowledged"));
        assert_eq!(std::fs::read(claim.join("request.cbor")).unwrap(), packet);
        assert_eq!(std::fs::read(claim.join("intent.wire")).unwrap(), intent);
        let drain = ic_blob_storage_wire::frame::encode(
            &Command::Drain(1),
            ic_wire::Encoding::Frame {
                method: ic_wire::method_id("blob_update"),
                direction: ic_wire::Direction::Request,
            },
            RPC_LIMITS,
        )
        .unwrap();
        self.pic
            .update_call(self.canister, self.manager, "blob_update", drain)
            .await
            .unwrap();
        let output = inspect(self.directory, self.url, self.canister, "1").await;
        succeeded(&output);
        assert!(support::stdout(&output).contains("attempt=1 active=false"));

        claim
    }

    async fn check_interrupted_drain(
        &self,
        claim: &Path,
        wasm: Vec<u8>,
        input: &Installation,
    ) -> CanisterId {
        // A crash after claiming but before transmission is deliberately unrecoverable
        // by dispatch. A new record/request ID cannot bypass that same target attempt.
        let stranded = self.pic.create_canister().await;
        self.pic.add_cycles(stranded, 10_000_000_000_000).await;
        self.pic
            .install_canister(stranded, wasm, encode(input), None)
            .await;
        let stranded_claim = self.directory.join("stranded");
        let output = command(self.directory, self.url, stranded, "1", "prepare-drain")
            .arg("--record")
            .arg(&stranded_claim)
            .args(["--attempt", "1"])
            .output()
            .await
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let stranded_target = self.custody.join(&self.network).join(stranded.to_text());
        std::fs::create_dir_all(&stranded_target).unwrap();
        std::fs::write(stranded_target.join("attempt-1.claim"), []).unwrap();
        let retry_claim = self.directory.join("stranded-new-request");
        let output = command(self.directory, self.url, stranded, "1", "prepare-drain")
            .arg("--record")
            .arg(&retry_claim)
            .args(["--attempt", "1"])
            .output()
            .await
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_ne!(
            std::fs::read(stranded_claim.join("request.cbor")).unwrap(),
            std::fs::read(retry_claim.join("request.cbor")).unwrap()
        );
        refused(
            &command(self.directory, self.url, stranded, "1", "dispatch-drain")
                .arg("--record")
                .arg(&retry_claim)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already claimed",
        );
        refused(
            &command(self.directory, self.url, stranded, "1", "observe-drain")
                .arg("--record")
                .arg(&stranded_claim)
                .output()
                .await
                .unwrap(),
            "outcome unavailable",
        );
        for transition in [Command::Activate(1), Command::Drain(2)] {
            let bytes = ic_blob_storage_wire::frame::encode(
                &transition,
                ic_wire::Encoding::Frame {
                    method: ic_wire::method_id("blob_update"),
                    direction: ic_wire::Direction::Request,
                },
                RPC_LIMITS,
            )
            .unwrap();
            self.pic
                .update_call(self.canister, self.manager, "blob_update", bytes)
                .await
                .unwrap();
        }
        let output = self
            .command("observe-drain")
            .arg("--record")
            .arg(claim)
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("historical outcome only"));

        stranded
    }

    async fn stop_current_attempt(&self, stranded: CanisterId) -> Claims {
        let stop_claim = self.directory.join("stop");
        refused(
            &command(self.directory, self.url, stranded, "1", "prepare-stop")
                .arg("--record")
                .arg(&stop_claim)
                .args(["--attempt", "1"])
                .output()
                .await
                .unwrap(),
            "current admission does not permit",
        );
        assert!(!stop_claim.exists());
        // The Blob self.manager is not automatically a platform controller.
        let refused_stop = self
            .command("prepare-stop")
            .arg("--record")
            .arg(&stop_claim)
            .args(["--attempt", "2"])
            .output()
            .await
            .unwrap();
        assert!(!refused_stop.status.success());
        assert!(!stop_claim.exists());
        let controller = self.manager;
        self.pic
            .set_controllers(self.canister, None, vec![controller])
            .await
            .unwrap();
        let output = self
            .command("prepare-stop")
            .arg("--record")
            .arg(&stop_claim)
            .args(["--attempt", "2"])
            .output()
            .await
            .unwrap();
        succeeded(&output);
        let stop_packet = std::fs::read(stop_claim.join("request.cbor")).unwrap();
        refused(
            &self
                .command("observe-drain")
                .arg("--record")
                .arg(&stop_claim)
                .output()
                .await
                .unwrap(),
            "fields do not match intent",
        );
        // A previously prepared stop cannot cross activation or a newer drain attempt.
        for transition in [Command::Activate(2), Command::Drain(3)] {
            self.pic
                .update_call(
                    self.canister,
                    controller,
                    "blob_update",
                    ic_blob_storage_wire::frame::encode(
                        &transition,
                        ic_wire::Encoding::Frame {
                            method: ic_wire::method_id("blob_update"),
                            direction: ic_wire::Direction::Request,
                        },
                        RPC_LIMITS,
                    )
                    .unwrap(),
                )
                .await
                .unwrap();
            refused(
                &self
                    .command("dispatch-stop")
                    .arg("--record")
                    .arg(&stop_claim)
                    .args(self.dispatch_args())
                    .output()
                    .await
                    .unwrap(),
                "current admission does not permit",
            );
            assert!(
                !self
                    .target_directory()
                    .join("attempt-2.stop.claim")
                    .exists()
            );
        }
        assert_eq!(
            std::fs::read(stop_claim.join("request.cbor")).unwrap(),
            stop_packet
        );
        let current_stop = self.directory.join("current-stop");
        let output = self
            .command("prepare-stop")
            .arg("--record")
            .arg(&current_stop)
            .args(["--attempt", "3"])
            .output()
            .await
            .unwrap();
        succeeded(&output);
        refused(
            &self
                .command("observe-stop")
                .arg("--record")
                .arg(&current_stop)
                .output()
                .await
                .unwrap(),
            "platform=Running",
        );
        let unused_stop = self.directory.join("unused-stop");
        let output = self
            .command("prepare-stop")
            .arg("--record")
            .arg(&unused_stop)
            .args(["--attempt", "3"])
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert_ne!(
            std::fs::read(unused_stop.join("request.cbor")).unwrap(),
            std::fs::read(current_stop.join("request.cbor")).unwrap()
        );
        let output = self
            .command("dispatch-stop")
            .arg("--record")
            .arg(&current_stop)
            .args(self.dispatch_args())
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(
            self.target_directory()
                .join("attempt-3.stop.claim")
                .is_file()
        );
        let output = self
            .command("observe-stop")
            .arg("--record")
            .arg(&current_stop)
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("original=acknowledged platform=Stopped"));
        // Stopped state cannot fabricate acknowledgment of another, unsent request
        // or authorize dispatch of that replacement request ID.
        let output = self
            .command("observe-stop")
            .arg("--record")
            .arg(&unused_stop)
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("original=unavailable platform=Stopped"));
        refused(
            &self
                .command("dispatch-stop")
                .arg("--record")
                .arg(&unused_stop)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already claimed",
        );
        refused(
            &self
                .command("dispatch-stop")
                .arg("--record")
                .arg(&current_stop)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already claimed",
        );

        Claims {
            acknowledged: current_stop,
            unused: unused_stop,
        }
    }

    async fn upgrade_after_stop(&self, stop: &Claims) -> Claims {
        let upgrade_claim = self.directory.join("upgrade");
        let unused_upgrade = self.directory.join("unused-upgrade");
        let next_wasm = self.directory.join("next.wasm");
        std::fs::copy(self.directory.join("host.wasm"), &next_wasm).unwrap();
        // A stopped observation cannot substitute for the original stop acknowledgment.
        refused(
            &self
                .upgrade_command("prepare-upgrade", &upgrade_claim, &stop.unused)
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap(),
            "requires original stop acknowledgment",
        );
        assert!(!upgrade_claim.exists());
        refused(
            &self
                .upgrade_command("prepare-upgrade", &upgrade_claim, &stop.acknowledged)
                .args(["--attempt", "2"])
                .output()
                .await
                .unwrap(),
            "predecessor attempt mismatch",
        );
        assert!(!upgrade_claim.exists());
        for record in [&upgrade_claim, &unused_upgrade] {
            let output = self
                .upgrade_command("prepare-upgrade", record, &stop.acknowledged)
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap();
            succeeded(&output);
        }
        // A different candidate cannot be substituted when observing or dispatching
        // a retained request, even when it has a syntactically valid Wasm header.
        std::fs::write(&next_wasm, b"\0asm\x01\0\0\0\xff").unwrap();
        refused(
            &self
                .upgrade_command("observe-upgrade", &upgrade_claim, &stop.acknowledged)
                .output()
                .await
                .unwrap(),
            "fields do not match intent",
        );
        std::fs::copy(self.directory.join("host.wasm"), &next_wasm).unwrap();
        // Same-Wasm upgrades need an original result even before any bytes change.
        refused(
            &self
                .upgrade_command("observe-upgrade", &upgrade_claim, &stop.acknowledged)
                .output()
                .await
                .unwrap(),
            "outcome unresolved",
        );
        refused(
            &self
                .upgrade_command("observe-upgrade", &upgrade_claim, &stop.unused)
                .output()
                .await
                .unwrap(),
            "predecessor identity mismatch",
        );
        let stop_marker = self.target_directory().join("attempt-3.stop.claim");
        let original_marker = std::fs::read(&stop_marker).unwrap();
        // Explicit corruption substitute: wrong predecessor claim must refuse before
        // publishing upgrade exposure, and restored fixture bytes allow normal dispatch.
        std::fs::write(&stop_marker, [0; 32]).unwrap();
        refused(
            &self
                .upgrade_command("dispatch-upgrade", &upgrade_claim, &stop.acknowledged)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "claim does not match predecessor",
        );
        assert!(
            !self
                .target_directory()
                .join("attempt-3.upgrade.claim")
                .exists()
        );
        std::fs::write(&stop_marker, original_marker).unwrap();
        let output = self
            .upgrade_command("dispatch-upgrade", &upgrade_claim, &stop.acknowledged)
            .args(self.dispatch_args())
            .output()
            .await
            .unwrap();
        succeeded(&output);
        let output = self
            .upgrade_command("observe-upgrade", &upgrade_claim, &stop.acknowledged)
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("replacement Wasm matched, platform=Stopped"));
        refused(
            &self
                .upgrade_command("observe-upgrade", &unused_upgrade, &stop.acknowledged)
                .output()
                .await
                .unwrap(),
            "outcome unresolved",
        );
        refused(
            &self
                .upgrade_command("dispatch-upgrade", &unused_upgrade, &stop.acknowledged)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already claimed",
        );

        Claims {
            acknowledged: upgrade_claim,
            unused: unused_upgrade,
        }
    }

    async fn start_after_upgrade(&self, stop: &Claims, upgrade: &Claims) -> Claims {
        let start_claim = self.directory.join("start");
        let unused_start = self.directory.join("unused-start");
        refused(
            &self
                .start_command(
                    "prepare-start",
                    &start_claim,
                    &upgrade.unused,
                    &stop.acknowledged,
                )
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap(),
            "outcome unresolved",
        );
        assert!(!start_claim.exists());
        refused(
            &self
                .start_command(
                    "prepare-start",
                    &start_claim,
                    &upgrade.acknowledged,
                    &stop.acknowledged,
                )
                .args(["--attempt", "2"])
                .output()
                .await
                .unwrap(),
            "predecessor attempt mismatch",
        );
        assert!(!start_claim.exists());
        for record in [&start_claim, &unused_start] {
            let output = self
                .start_command(
                    "prepare-start",
                    record,
                    &upgrade.acknowledged,
                    &stop.acknowledged,
                )
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap();
            succeeded(&output);
        }
        // Start checks both predecessor claims, including the transitive stop.
        for marker in [
            &self.target_directory().join("attempt-3.stop.claim"),
            &self.target_directory().join("attempt-3.upgrade.claim"),
        ] {
            let saved = std::fs::read(marker).unwrap();
            std::fs::write(marker, [0; 32]).unwrap();
            refused(
                &self
                    .start_command(
                        "dispatch-start",
                        &start_claim,
                        &upgrade.acknowledged,
                        &stop.acknowledged,
                    )
                    .args(self.dispatch_args())
                    .output()
                    .await
                    .unwrap(),
                "claim does not match predecessor",
            );
            assert!(
                !self
                    .target_directory()
                    .join("attempt-3.start.claim")
                    .exists()
            );
            std::fs::write(marker, saved).unwrap();
        }
        let output = self
            .start_command(
                "dispatch-start",
                &start_claim,
                &upgrade.acknowledged,
                &stop.acknowledged,
            )
            .args(self.dispatch_args())
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("attempt=3 active=false"));
        let output = self
            .start_command(
                "observe-start",
                &start_claim,
                &upgrade.acknowledged,
                &stop.acknowledged,
            )
            .output()
            .await
            .unwrap();
        succeeded(&output);
        refused(
            &self
                .start_command(
                    "observe-start",
                    &unused_start,
                    &upgrade.acknowledged,
                    &stop.acknowledged,
                )
                .output()
                .await
                .unwrap(),
            "outcome unresolved",
        );
        refused(
            &self
                .start_command(
                    "dispatch-start",
                    &unused_start,
                    &upgrade.acknowledged,
                    &stop.acknowledged,
                )
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already claimed",
        );
        // An old stop acknowledgment does not hide that the host is now running.
        refused(
            &self
                .command("observe-stop")
                .arg("--record")
                .arg(&stop.acknowledged)
                .output()
                .await
                .unwrap(),
            "platform=Running",
        );
        let output = inspect(self.directory, self.url, self.canister, "1").await;
        succeeded(&output);
        assert!(support::stdout(&output).contains("attempt=3 active=false"));

        Claims {
            acknowledged: start_claim,
            unused: unused_start,
        }
    }

    async fn activate_after_start(&self, stop: &Claims, upgrade: &Claims, start: &Claims) {
        let activation = self.directory.join("activation");
        let unused_activation = self.directory.join("unused-activation");
        let activate_command = |operation: &str, record: &Path, start: &Path| {
            let mut command =
                self.start_command(operation, record, &upgrade.acknowledged, &stop.acknowledged);
            command.arg("--start-record").arg(start);
            command
        };
        refused(
            &activate_command("prepare-activate", &activation, &start.unused)
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap(),
            "outcome unresolved",
        );
        assert!(!activation.exists());
        refused(
            &activate_command("prepare-activate", &activation, &start.acknowledged)
                .args(["--attempt", "2"])
                .output()
                .await
                .unwrap(),
            "predecessor attempt mismatch",
        );
        assert!(!activation.exists());
        for record in [&activation, &unused_activation] {
            let output = activate_command("prepare-activate", record, &start.acknowledged)
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap();
            succeeded(&output);
        }
        for marker in [
            &self.target_directory().join("attempt-3.stop.claim"),
            &self.target_directory().join("attempt-3.upgrade.claim"),
            &self.target_directory().join("attempt-3.start.claim"),
        ] {
            let saved = std::fs::read(marker).unwrap();
            std::fs::write(marker, [0; 32]).unwrap();
            refused(
                &activate_command("dispatch-activate", &activation, &start.acknowledged)
                    .args(self.dispatch_args())
                    .output()
                    .await
                    .unwrap(),
                "claim does not match predecessor",
            );
            assert!(
                !self
                    .target_directory()
                    .join("attempt-3.activate.claim")
                    .exists()
            );
            std::fs::write(marker, saved).unwrap();
        }
        let output = activate_command("dispatch-activate", &activation, &start.acknowledged)
            .args(self.dispatch_args())
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("attempt=3 active=true"));
        let output = activate_command("observe-activate", &activation, &start.acknowledged)
            .output()
            .await
            .unwrap();
        succeeded(&output);
        assert!(support::stdout(&output).contains("attempt=3 active=true"));
        refused(
            &activate_command("observe-activate", &unused_activation, &start.acknowledged)
                .output()
                .await
                .unwrap(),
            "outcome unresolved",
        );
        for record in [&activation, &unused_activation] {
            refused(
                &activate_command("dispatch-activate", record, &start.acknowledged)
                    .args(self.dispatch_args())
                    .output()
                    .await
                    .unwrap(),
                "already claimed",
            );
        }
        let after_active = self.directory.join("activation-after-active");
        refused(
            &activate_command("prepare-activate", &after_active, &start.acknowledged)
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap(),
            "does not match the current drained attempt",
        );
        assert!(!after_active.exists());
        refused(
            &self
                .start_command(
                    "observe-start",
                    &start.acknowledged,
                    &upgrade.acknowledged,
                    &stop.acknowledged,
                )
                .output()
                .await
                .unwrap(),
            "does not match the current drained attempt",
        );
        // A newer drain must survive even an activation that reaches execution late.
        for transition in [Command::Drain(4), Command::Activate(3)] {
            let bytes = self
                .pic
                .update_call(
                    self.canister,
                    self.manager,
                    "blob_update",
                    ic_blob_storage_wire::frame::encode(
                        &transition,
                        ic_wire::Encoding::Frame {
                            method: ic_wire::method_id("blob_update"),
                            direction: ic_wire::Direction::Request,
                        },
                        RPC_LIMITS,
                    )
                    .unwrap(),
                )
                .await
                .unwrap();
            let outcome: Result<ic_blob_storage::protocol::Outcome, ic_blob_storage::local::Error> =
                ic_blob_storage_wire::frame::decode(
                    &bytes,
                    ic_wire::Encoding::Frame {
                        method: ic_wire::method_id("blob_update"),
                        direction: ic_wire::Direction::Response,
                    },
                    RPC_LIMITS,
                )
                .unwrap();
            if matches!(transition, Command::Activate(_)) {
                assert_eq!(
                    outcome,
                    Err(ic_blob_storage::local::Error::MaintenanceAttempt)
                );
            } else {
                assert!(outcome.is_ok());
            }
            refused(
                &self
                    .start_command(
                        "observe-start",
                        &start.acknowledged,
                        &upgrade.acknowledged,
                        &stop.acknowledged,
                    )
                    .output()
                    .await
                    .unwrap(),
                "does not match the current drained attempt",
            );
        }
        refused(
            &activate_command("observe-activate", &activation, &start.acknowledged)
                .output()
                .await
                .unwrap(),
            "acknowledged historically; current admission differs",
        );
        let stale_activation = self.directory.join("stale-activation");
        refused(
            &activate_command("prepare-activate", &stale_activation, &start.acknowledged)
                .args(["--attempt", "3"])
                .output()
                .await
                .unwrap(),
            "does not match the current drained attempt",
        );
        assert!(!stale_activation.exists());
        let output = inspect(self.directory, self.url, self.canister, "1").await;
        assert!(output.status.success());
        assert!(support::stdout(&output).contains("attempt=4 active=false"));
    }

    async fn check_rejected_upgrade(&self) {
        // A definitive install rejection retains the old state and the dispatch claim.
        let failure_stop = self.directory.join("failure-stop");
        let output = self
            .command("prepare-stop")
            .arg("--record")
            .arg(&failure_stop)
            .args(["--attempt", "4"])
            .output()
            .await
            .unwrap();
        succeeded(&output);
        let output = self
            .command("dispatch-stop")
            .arg("--record")
            .arg(&failure_stop)
            .args(self.dispatch_args())
            .output()
            .await
            .unwrap();
        succeeded(&output);
        std::fs::write(self.directory.join("next.wasm"), b"\0asm\x01\0\0\0\xff").unwrap();
        let failed_upgrade = self.directory.join("failed-upgrade");
        let output = self
            .upgrade_command("prepare-upgrade", &failed_upgrade, &failure_stop)
            .args(["--attempt", "4"])
            .output()
            .await
            .unwrap();
        succeeded(&output);
        let output = self
            .upgrade_command("dispatch-upgrade", &failed_upgrade, &failure_stop)
            .args(self.dispatch_args())
            .output()
            .await
            .unwrap();
        assert!(!output.status.success());
        refused(
            &self
                .upgrade_command("observe-upgrade", &failed_upgrade, &failure_stop)
                .output()
                .await
                .unwrap(),
            "original upgrade rejected",
        );
        let failed_start = self.directory.join("failed-start");
        refused(
            &self
                .start_command(
                    "prepare-start",
                    &failed_start,
                    &failed_upgrade,
                    &failure_stop,
                )
                .args(["--attempt", "4"])
                .output()
                .await
                .unwrap(),
            "original upgrade rejected",
        );
        assert!(!failed_start.exists());
        refused(
            &self
                .upgrade_command("dispatch-upgrade", &failed_upgrade, &failure_stop)
                .args(self.dispatch_args())
                .output()
                .await
                .unwrap(),
            "already claimed",
        );
        let output = self
            .command("observe-stop")
            .arg("--record")
            .arg(&failure_stop)
            .output()
            .await
            .unwrap();
        succeeded(&output);
        for forbidden in ["reinstall", "upgrade", "activate", "start", "snapshot-load"] {
            let output = tokio::process::Command::new(std::env::var_os("BLOB_CLI").unwrap())
                .arg(forbidden)
                .output()
                .await
                .unwrap();
            refused(&output, "unrecognized subcommand");
        }
    }
}
