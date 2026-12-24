"""The byte widths the engine's formats fix, each once. A module that publishes one under a name of its own names it from here."""

from __future__ import annotations

ID_BYTES = 16
"""An id: a uuid (RFC 9562)."""

ID_RANDOM_BYTES = 10
"""The bytes of an id that its time and version do not fix, which a derived id takes from the start of its seed."""

HASH_BYTES = 32
"""A sha256 digest: a leaf, a head, a root."""

KEY_BYTES = 32
"""An Ed25519 seed or public key (RFC 8032)."""

SIGNATURE_BYTES = 64
"""An Ed25519 signature (RFC 8032)."""
