"""Made by sdk/python/scripts/routes.py from docs/contract.json, the front's own answer to `GET /v1/contract`: never edited by hand.

Written again by: python3 sdk/python/scripts/routes.py python-bodies > sdk/python/src/sysregister/bodies.py
Every request body the contract shows a schema of. A field the contract lets a sender leave out is left out, never sent as null.
"""

from typing import Literal, NotRequired, TypedDict

__all__ = [
    "Environment",
    "Target",
    "VerifySubject",
    "ProofBody",
    "IssueBody",
    "KeyBody",
    "CreationBody",
    "FactorBody",
    "ActBody",
    "FactoredActBody",
    "BodyActBody",
    "ReadBody",
    "DeployActBody",
    "DeployBody",
    "CarriedBody",
    "StartBody",
    "WallBody",
    "OrganizationBody",
    "ProductBody",
    "MemberBody",
    "NamedActRequest",
    "NamedReadRequest",
    "LiveBody",
    "NewKeyBody",
    "EndKeyBody",
    "DeleteBody",
    "WebhookBody",
    "EnableWebhookBody",
    "ReadinessBody",
    "ExportBody",
    "VerifyBody",
    "InvitedDeveloperBody",
    "RenameProductBody",
    "StopProductBody",
    "RestoreProductBody",
    "AdminStopProductBody",
    "AdminRestoreProductBody",
    "AdminDeleteProductBody",
    "AdminRollbackProductBody",
    "RemoveMemberBody",
    "TokenIssuerBody",
    "AddTokenKeyBody",
    "TokenKeySettingsBody",
    "SignInBody",
    "EffectBody",
    "ActsBody",
]

Environment = Literal["sandbox", "live"]
"""The environment a wall belongs to (ADR 0005 section 3): its name on the wire is its case's name in lower case."""

Target = Literal["sandbox", "production"]
"""The environment a deploy moves or a key is of, as the developer names it: the sandbox wall or the product's live wall."""

VerifySubject = Literal["record", "act"]
"""What `POST /v1/products/{product}/walls/{wall}/verify` checks: a record or an act."""


class ProofBody(TypedDict):
    """Sent as `proof`, `project_proof`, `wall_proof`. A read's or an act's proof: the claim's ids, the key, the signature and the claim's custom key when it names one. Its wall is the path's."""

    action: str
    agent: str
    custom: NotRequired[str]
    """the claim's operation key, the engine operation identity of an act (independent of the trigger id `id`); left out when the claim names none"""
    id: str
    key: str
    origin: str
    signature: str
    """the key's signature over the claim"""


class IssueBody(TypedDict):
    """The body of `POST /v1/walls`."""

    environment: Environment
    """an environment's name: sandbox or live"""


class KeyBody(TypedDict):
    """Sent as `key`."""

    agent: str
    id: str
    origin: str
    public: str
    """the key's 32 public bytes"""


class CreationBody(TypedDict):
    """The body of `POST /v1/walls/{wall}/founding`."""

    command: str
    """the signed founding command's stored bytes"""
    environment: NotRequired[Environment]
    """the environment the wall was issued in, sandbox or live (contract 13); left out by a contract 12 body"""
    key: KeyBody


class FactorBody(TypedDict):
    """Sent as `second_factor`. The portal's word that a second factor was passed at `at`, for a live key's act."""

    at: int
    """microseconds"""
    proof: ProofBody


class ActBody(TypedDict):
    """One form of the body of `POST /v1/products/{product}/walls/{wall}/acts`."""

    command: str
    """the signed command's stored bytes"""
    second_factor: NotRequired[FactorBody]


class FactoredActBody(TypedDict):
    """`ActBody` with its `second_factor`, always sent."""

    command: str
    """the signed command's stored bytes"""
    second_factor: FactorBody


class BodyActBody(TypedDict):
    """One form of the body of `POST /v1/products/{product}/walls/{wall}/acts`."""

    body: str
    """the act's JSON body, exactly as signed"""
    hash: str
    """the 32 bytes the claim signs: the hash of the body's exact bytes"""
    proof: ProofBody
    second_factor: NotRequired[FactorBody]


class ReadBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/reads`."""

    proof: ProofBody
    unit: str


class DeployActBody(TypedDict):
    """Sent as `acts`."""

    command: str
    """the signed command's stored bytes"""
    wall: str


class DeployBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/deploy`."""

    acts: list[DeployActBody]
    definitions: str
    """the definitions file's text"""
    ends_kinds: NotRequired[bool]
    """true when the caller signs the deprecate and keep steps; left out or false, no such step is asked and the answer's left_out names the kinds"""
    environment: Target
    """the environment to move: sandbox or production"""
    project_proof: ProofBody
    reason: NotRequired[str]
    """why the developer deploys, which every step is signed with; null or left out by a caller written before it was asked, whose acts record that no reason was stated"""
    wall: str
    wall_proof: ProofBody


class CarriedBody(TypedDict):
    """Sent as `carried`. Both ids are sent, or the front refuses the body."""

    developer: NotRequired[str]
    """the developer's id, issued on the platform wall"""
    organization: NotRequired[str]
    """the organization's id, issued on the platform wall"""


class StartBody(TypedDict):
    """The body of `POST /v1/platform/developer`."""

    account: str
    """the developer's account at the portal"""
    carried: NotRequired[CarriedBody]
    organization: str
    """the organization's name"""


class WallBody(TypedDict):
    """Sent as `live`, `project`, `sandbox`. A developer who sends no command and no key has the front found the wall with the product's keeper."""

    command: NotRequired[str]
    """the signed founding command's stored bytes; left out when the front founds the wall"""
    key: NotRequired[KeyBody]
    wall: str


class OrganizationBody(TypedDict):
    """`WallBody` with its `command` and `key`, always sent."""

    command: str
    """the signed founding command's stored bytes; left out when the front founds the wall"""
    key: KeyBody
    wall: str


class ProductBody(TypedDict):
    """The body of `POST /v1/platform/products`."""

    developer: str
    live: NotRequired[WallBody]
    name: str
    """the product's name"""
    organization: str
    product: NotRequired[str]
    """the product's id, issued on the platform wall"""
    project: NotRequired[WallBody]
    sandbox: NotRequired[WallBody]
    second_factor: NotRequired[FactorBody]


class MemberBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/members`."""

    developer: str
    sandbox: WallBody


class NamedActRequest(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/acts/named`."""

    body: str
    """the act's JSON body as the developer writes it: a fact names its attribute by `name`, and a start may leave out the version of its kind"""
    project: str
    proof: ProofBody


class NamedReadRequest(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/units/{unit}/named`."""

    names: list[str]
    """a fact's name"""
    project: str
    proof: ProofBody


class LiveBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/live`."""

    developer: str
    live: WallBody
    second_factor: NotRequired[FactorBody]


class NewKeyBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/keys`."""

    developer: str
    environment: Target
    """the key's environment: sandbox or production"""
    name: NotRequired[str]
    """the key's name: its actor's name; required for a key made after keys carried metadata"""
    reason: NotRequired[str]
    """why the key is made; required for a key made after keys carried metadata"""
    role: NotRequired[str]
    """the key's role: read, write, read-write, deploy, admin, erase (never alone), or one of the developer's own"""
    second_factor: NotRequired[FactorBody]
    tag: NotRequired[str]
    """the key's actor tag: person, agent, background work, service, or one of the developer's own"""


class EndKeyBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/keys/{key}/end`."""

    developer: str


class DeleteBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/delete`."""

    developer: str


class WebhookBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/webhooks`."""

    url: str
    """the https address deliveries are posted to"""


class EnableWebhookBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/webhooks/{endpoint}/enable`."""


class ReadinessBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/readiness-runs`."""

    suiteExit: NotRequired[int]
    """the exit status of the product's own suite run against the sandbox, 0 when it passed (contract 19, readiness check 6); left out by a contract 18 body, and check 6 then fails as not measured"""
    version: int
    """the kind version measured, from 1"""


class ExportBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/exports`."""


class VerifyBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/verify`."""

    id: str
    kind: VerifySubject
    """record or act"""


class InvitedDeveloperBody(TypedDict):
    """The body of `POST /v1/platform/organizations/{organization}/developers`."""

    account: str
    """the invited person's account at the portal"""
    developer: NotRequired[str]
    """the developer's id, issued on the platform wall"""


class RenameProductBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/rename`."""

    developer: str
    name: str
    """the product's new name"""


class StopProductBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/stop`."""

    developer: str


class RestoreProductBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/restore`."""

    developer: str


class AdminStopProductBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/admin/stop`."""

    admin: NotRequired[str]
    """the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field"""
    reason: str
    """why the administration orders it: an admin's order or a policy violation"""


class AdminRestoreProductBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/admin/restore`."""

    admin: NotRequired[str]
    """the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field"""
    reason: str
    """why the administration orders it: an admin's order or a policy violation"""


class AdminDeleteProductBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/admin/delete`."""

    admin: NotRequired[str]
    """the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field"""
    reason: str
    """why the administration orders it: an admin's order or a policy violation"""


class AdminRollbackProductBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/admin/rollback`."""

    admin: NotRequired[str]
    """the administrator who orders it, by the version 7 id the control plane's ledger records them under; left out by an admin console older than this field"""
    reason: str
    """why the administration orders it: an admin's order or a policy violation"""


class RemoveMemberBody(TypedDict):
    """The body of `POST /v1/platform/products/{product}/members/{member}/remove`."""

    developer: str


class TokenIssuerBody(TypedDict):
    """Sent as `issuers`."""

    audience: str
    """the client id the issuer's ID tokens must name in aud"""
    discovery: str
    """the https address of the issuer's OpenID Connect discovery document"""
    issuer: str
    """the issuer's iss, exactly as its ID tokens name it"""


class AddTokenKeyBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/token-keys`."""

    issuerFact: str
    issuers: list[TokenIssuerBody]
    kind: str
    """the name of the agent kind in force on the wall that a user is started under"""
    moreRoles: list[str]
    """another grant node of the wall a user who signs in for the first time joins"""
    origins: list[str]
    """an origin a sign-in may come from: scheme, host and port, as a browser sends Origin"""
    role: str
    subjectFact: str
    tokenFact: NotRequired[str]
    """the sensitive fact of the kind that keeps the ID token of each device's sign-in"""


class TokenKeySettingsBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/token-keys/{publishable}/settings`."""

    issuerFact: str
    issuers: list[TokenIssuerBody]
    kind: str
    """the name of the agent kind in force on the wall that a user is started under"""
    moreRoles: list[str]
    """another grant node of the wall a user who signs in for the first time joins"""
    origins: list[str]
    """an origin a sign-in may come from: scheme, host and port, as a browser sends Origin"""
    role: str
    subjectFact: str
    tokenFact: NotRequired[str]
    """the sensitive fact of the kind that keeps the ID token of each device's sign-in"""


class SignInBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/sign-in`."""

    public: str
    """the 32 public bytes of the Ed25519 key the browser made"""
    publishable: str
    token: str
    """the OpenID Connect ID token, its nonce base64url(SHA-256(public))"""


class EffectBody(TypedDict):
    """The body of `POST /v1/products/{product}/walls/{wall}/effects/reserve`, `POST /v1/products/{product}/walls/{wall}/effects/confirm`, `POST /v1/products/{product}/walls/{wall}/effects/release`, `POST /v1/products/{product}/walls/{wall}/effects/reconcile`."""

    key: str
    """the stable operation key text, 1 to 255 bytes, tied to the operation identity"""


ActsBody = ActBody | BodyActBody
"""The body of `POST /v1/products/{product}/walls/{wall}/acts`: one of its forms."""
