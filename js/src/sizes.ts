// The byte widths the engine's formats fix, each once. Internal: index.ts does not export it.

/** An id: a uuid (RFC 9562). */
export const ID_BYTES = 16;

/** The bytes of an id that its time and version do not fix, which a derived id takes from the start of its seed. */
export const ID_RANDOM_BYTES = 10;

/** A sha256 digest: a leaf, a head, a root. */
export const HASH_BYTES = 32;

/** An Ed25519 seed or public key (RFC 8032). */
export const KEY_BYTES = 32;

/** An Ed25519 signature (RFC 8032). */
export const SIGNATURE_BYTES = 64;
