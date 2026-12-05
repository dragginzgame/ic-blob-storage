export function copyBytes(value, maximum) {
  if (!(value instanceof Uint8Array) || !(value.buffer instanceof ArrayBuffer)
      || value.byteLength === 0 || value.byteLength > maximum) {
    throw new TypeError("Expected bounded, nonempty, non-shared Uint8Array bytes");
  }
  return new Uint8Array(value);
}

export function hex(bytes) {
  return Array.from(bytes, byte => byte.toString(16).padStart(2, "0")).join("");
}

export function hashText(bytes) {
  return `sha256:${hex(bytes)}`;
}

export async function sha256(bytes) {
  return hashText(new Uint8Array(await crypto.subtle.digest("SHA-256", bytes)));
}
