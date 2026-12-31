// The HTTP names every request and answer of the SDK is written with, each once. The front's own headers are in wire.ts (`PROOF_HEADER`,
// `PRODUCT_HEADER`) and the routes in routes.ts. Internal: index.ts does not export it.

export const HEADER = {
  contentType: "content-type",
  origin: "origin",
  retryAfter: "retry-after",
  userAgent: "user-agent",
} as const;

/** The media type of every body the SDK sends. */
export const JSON_MEDIA = "application/json";

/** The statuses the SDK reads an answer by; any other is a refusal, read by its code. */
export const STATUS = {
  ok: 200,
  forbidden: 403,
  unavailable: 503,
} as const;

/** Gateway and redirect statuses that can answer instead of the front: a body with no contract refusal or outcome is a transport error carrying the status. */
export const GATEWAY_STATUSES: readonly number[] = [301, 302, 303, 307, 308, 502, 503, 504];
