// Historical proof authentication only: no signing, fetching or provider admission.
import { inspectCallIngress } from "@tokostudios/ic-platform/agent";
import { Certificate, lookupResultToBuffer } from "@tokostudios/ic-platform/certification";
import { parseCanonicalPrincipal } from "@tokostudios/ic-platform/principal";
import { IDL } from "@tokostudios/ic-platform/candid";

import { copyBytes, hex, sha256 } from "./bytes.js";
export { sha256 };

const equal = (a, b) => a?.length === b.length && a.every((value, i) => value === b[i]);
/** Authenticate the exact original certified reply. Expired ingress/certificates
 * remain historical evidence, never current permission or provider acceptance.
 * The application independently supplies all expected bindings and trust bytes.
 */
export async function authenticateCertificate(input) {
  const { issuer, uploader, root } = input;
  const owner = parseCanonicalPrincipal(issuer);
  const sender = parseCanonicalPrincipal(uploader);
  if (owner.isAnonymous() || sender.isAnonymous() || issuer === "aaaaa-aa"
      || typeof root !== "string" || !/^sha256:[0-9a-f]{64}$/.test(root)) {
    throw new TypeError("Invalid original proof binding");
  }
  // Snapshot every input before cryptographic awaits; no caller buffer is retained.
  const request = copyBytes(input.request, 8192);
  const bytes = copyBytes(input.certificate, 128 * 1024);
  const rootKey = copyBytes(input.rootKey, 1024);
  const original = inspectCallIngress(request);
  if (original.sender.toText() !== uploader || original.canisterId.toText() !== issuer
      || original.methodName !== "_immutableObjectStorageCreateCertificate"
      || !equal(original.arg, IDL.encode([IDL.Text], [root]))) {
    throw new Error("Original request does not match proof bindings");
  }
  const certificate = await Certificate.create({ certificate: bytes, rootKey,
    principal: { canisterId: owner }, disableTimeVerification: true });
  const path = name => ["request_status", original.requestId, name];
  const status = lookupResultToBuffer(certificate.lookup_path(path("status")));
  if (!equal(status, new TextEncoder().encode("replied"))) throw new Error("Original request is not certified replied");
  const reply = lookupResultToBuffer(certificate.lookup_path(path("reply")));
  if (!reply || reply.length > 1024) throw new Error("Invalid bounded certified reply");
  const [value] = IDL.decode([IDL.Record({ method: IDL.Text, blob_hash: IDL.Text })], reply);
  if (value.method !== "upload" || value.blob_hash !== root) throw new Error("Certified reply has a different root or method");
  return Object.freeze({ root, issuer, uploader, bytes, request,
    requestId: hex(original.requestId),
    trustRootSha256: await sha256(rootKey), certificateSha256: await sha256(bytes) });
}
