"""The HTTP names every request and answer of the SDK is written with, each once.

The front's own headers are in `wire` (`PROOF_HEADER`, `PRODUCT_HEADER`) and its routes in `routes`.
"""

from __future__ import annotations

CONTENT_TYPE = "content-type"
ORIGIN = "origin"
RETRY_AFTER = "retry-after"
USER_AGENT_HEADER = "user-agent"

JSON_MEDIA = "application/json"
"""The media type of every body the SDK sends."""

OK = 200
FORBIDDEN = 403
UNAVAILABLE = 503

GATEWAY_STATUSES = (301, 302, 303, 307, 308, 502, 503, 504)
"""Gateway and redirect statuses that can answer instead of the front: a body with no contract refusal or outcome is a transport error carrying the status."""
