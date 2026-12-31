"""The platform: a developer, their product and the product's keys (ADR 0005 sections 2 and 4; crates/front/src/platform.rs, keys.rs).

    portal = sysregister.platform(url, KeyFile.parse("portal", text))
    started = portal.start_developer("dev@example.test", "Acme")
    project = portal.issue_wall("live")
    made = portal.add_product(started.developer, started.organization, "Shop", project)
    issued = portal.new_key(made.product, started.developer, "sandbox", "the shop's key", "the shop writes its sales", "service", "read-write")
    save(issued.text.take())    # the secret's text, given to this call alone
    db = sysregister.sreg(url, issued.secret)

A platform request is signed by the portal's key over its method, its path with its query and its body, never by a developer's secret key
(the secret is what the keys route returns). The front shows each secret once: this module returns it as a `SecretKey` whose `repr` shows
none and, beside it, as a `ShownOnce` that gives the text to one call. An answer that holds no `keys` gives `keys = None`; no default
stands in for them.
"""

from __future__ import annotations

import json
from dataclasses import dataclass

import httpx

from ._limits import SEALER_INTERVAL_SECONDS, SEALER_TIMEOUT_SECONDS
from .answers import (
    CreationAnswer as CreationAnswer,
    DeveloperInvited as DeveloperInvited,
    IssuedKey as IssuedKey,
    KeyList as KeyList,
    ListedKey as ListedKey,
    MemberRemoved as MemberRemoved,
    PlatformOperations as PlatformOperations,
    ProductDeleted as ProductDeleted,
    ProductRenamed as ProductRenamed,
    ProductRestored as ProductRestored,
    ProductRolledBack as ProductRolledBack,
    ProductStopped as ProductStopped,
    Telemetry as Telemetry,
    creation_answer_of,
    developer_invited_of,
    issued_key_of as issued_key_of,
    key_list_of,
    listed_key_of,
    member_removed_of,
    platform_operations_of,
    product_deleted_of,
    product_renamed_of,
    product_restored_of,
    product_rolled_back_of,
    product_stopped_of,
    telemetry_of,
)
from .bodies import (
    AdminDeleteProductBody,
    AdminRestoreProductBody,
    AdminRollbackProductBody,
    AdminStopProductBody,
    CreationBody,
    DeleteBody,
    EndKeyBody,
    Environment,
    InvitedDeveloperBody,
    IssueBody,
    LiveBody,
    MemberBody,
    NewKeyBody,
    ProductBody,
    RemoveMemberBody,
    RenameProductBody,
    RestoreProductBody,
    StartBody,
    StopProductBody,
    Target,
)
from .claim import Signer
from ._transport import blocking
from .client import Front, FrontCalls, PlatformIds
from .errors import SregRefusal
from .fields import Fields
from .ids import Id, parse_id
from .key import Place
from .keyfile import KeyFile
from .octets import from_base64
from .ops import query_of, target_of
from .wire import (
    DEVELOPER,
    END_KEY,
    FOUNDING,
    INVITED_DEVELOPER,
    KEYS_OF,
    NEW_KEY,
    ORGANIZATION_QUERY,
    PLATFORM_OPERATIONS,
    PLATFORM_TELEMETRY,
    PRODUCT_ADMIN_DELETE,
    PRODUCT_ADMIN_RESTORE,
    PRODUCT_ADMIN_ROLLBACK,
    PRODUCT_ADMIN_STOP,
    PRODUCT_DELETE,
    PRODUCT_LIVE,
    PRODUCT_MEMBER_REMOVE,
    PRODUCT_MEMBERS,
    PRODUCT_RENAME,
    PRODUCT_RESTORE,
    PRODUCT_STOP,
    PRODUCTS,
    PRODUCTS_OF,
    WALLS,
    path_of,
)


@dataclass(frozen=True)
class ProductKeys:
    """The developer's two secret keys, as a creation answered by an engine released before 2026-12-29 shows them once."""

    sandbox: IssuedKey
    production: IssuedKey


@dataclass(frozen=True)
class Foundings:
    """The transaction that founded each wall of a product, none for a wall the request did not found."""

    project: Id
    live: Id | None
    sandbox: Id | None


@dataclass(frozen=True)
class ProductMade:
    """A product made: its walls, their foundings and, when the front founded the project, the developer's keys."""

    product: Id
    name: str
    project_wall: Id
    live_wall: Id | None
    sandbox_wall: Id | None
    foundings: Foundings
    keys: ProductKeys | None


@dataclass(frozen=True)
class DeveloperStarted:
    """A developer started: their organization and its membership node."""

    developer: Id
    organization: Id
    membership: Id


@dataclass(frozen=True)
class LiveAdded:
    """A product's live wall founded under its project."""

    product: Id
    live_wall: Id
    founding: Id


@dataclass(frozen=True)
class MemberAdded:
    """A developer joined a product: their sandbox wall founded under its project."""

    product: Id
    developer: Id
    sandbox_wall: Id
    founding: Id


@dataclass(frozen=True)
class MemberJoined:
    """The sealer had signed the project's Agent kind and the developer joined, after `calls` calls."""

    added: MemberAdded
    calls: int


@dataclass(frozen=True)
class MemberRefusedAfterWaiting:
    """The front refused every call until the wait ran out: the last refusal, after `calls` calls."""

    refusal: SregRefusal
    calls: int


MemberOutcome = MemberJoined | MemberRefusedAfterWaiting
"""How a join that waits for the sealer ended: every alternative is a case."""


@dataclass(frozen=True)
class ProductListed:
    """A product of an organization; a fact is its stored bytes, or None when the product states none."""

    product: Id
    name: bytes | None
    project_wall: bytes | None
    live_wall: bytes | None


@dataclass(frozen=True)
class ProductList:
    organization: Id
    products: tuple[ProductListed, ...]


def _optional_id(fields: Fields, name: str) -> Id | None:
    return None if fields.is_null(name) else parse_id(fields.text(name))


def product_keys_of(fields: Fields) -> ProductKeys:
    """The `keys` object a product's creation shows once."""
    return ProductKeys(issued_key_of(fields.object("sandbox")), issued_key_of(fields.object("production")))


def product_made_of(fields: Fields) -> ProductMade:
    """The answer of `POST /v1/platform/products`; `keys` is None only when the answer has no `keys` field."""
    founded = fields.object("foundings")
    return ProductMade(
        product=parse_id(fields.text("product")),
        name=fields.text("name"),
        project_wall=parse_id(fields.text("project_wall")),
        live_wall=_optional_id(fields, "live_wall"),
        sandbox_wall=_optional_id(fields, "sandbox_wall"),
        foundings=Foundings(parse_id(founded.text("project")), _optional_id(founded, "live"), _optional_id(founded, "sandbox")),
        keys=product_keys_of(fields.object("keys")) if fields.has("keys") else None,
    )


def _stated(fact: Fields) -> bytes | None:
    return from_base64(fact.text("stated")) if fact.has("stated") else None


def portal_signer(portal_key: KeyFile, ids: PlatformIds) -> Signer:
    """The portal's key signing on the platform wall, by the ids the front names for it."""
    return Signer(portal_key.key, Place(ids.wall, ids.origin, ids.key, ids.agent))


class PlatformCalls:
    """The platform's routes, signed by the portal's key, for the blocking client (`Platform`) and the async one (`aio.platform`) alike."""

    def __init__(self, front: FrontCalls, portal: Signer, ids: PlatformIds) -> None:
        self._front = front
        self._portal = portal
        self._ids = ids

    async def close(self) -> None:
        """Closes the connections this client holds."""
        await self._front.close()

    async def issue_wall(self, environment: Environment) -> Id:
        """`POST /v1/walls`: a wall of `environment` issued on the portal's order, to be founded by a product's creation."""
        body: IssueBody = {"environment": environment}
        fields = await self._front.portal(WALLS, path_of(WALLS, {}), self._portal, self._ids.action, json.dumps(body))
        return parse_id(fields.text("wall"))

    async def found_wall(self, wall: Id, body: CreationBody) -> CreationAnswer:
        """`POST /v1/walls/{wall}/founding`: the wall `issue_wall` issued, founded alone with its first key and its founding act (`creation.creation_body`)."""
        target = path_of(FOUNDING, {"wall": wall})
        return creation_answer_of(await self._front.portal(FOUNDING, target, self._portal, self._ids.action, json.dumps(body)))

    async def start_developer(self, account: str, organization: str) -> DeveloperStarted:
        """`POST /v1/platform/developer`: a verified developer names their organization."""
        body: StartBody = {"account": account, "organization": organization}
        fields = await self._front.portal(DEVELOPER, path_of(DEVELOPER, {}), self._portal, self._ids.action, json.dumps(body))
        return DeveloperStarted(parse_id(fields.text("developer")), parse_id(fields.text("organization")), parse_id(fields.text("membership")))

    async def add_product(self, developer: Id, organization: Id, name: str, project: Id, live: Id | None = None, sandbox: Id | None = None) -> ProductMade:
        """`POST /v1/platform/products`: a product with its project wall, and its live and sandbox walls when given.

        Each wall is sent with no key, so the front founds it. No secret key of the developer comes with the creation: make each on
        the keys route with `new_key`.
        """
        body: ProductBody = {"developer": developer, "organization": organization, "name": name, "project": {"wall": project}}
        if live is not None:
            body["live"] = {"wall": live}
        if sandbox is not None:
            body["sandbox"] = {"wall": sandbox}
        return product_made_of(await self._front.portal(PRODUCTS, path_of(PRODUCTS, {}), self._portal, self._ids.action, json.dumps(body)))

    async def new_key(self, product: Id, developer: Id, environment: Target, name: str, reason: str, tag: str, role: str) -> IssuedKey:
        """`POST /v1/platform/products/{product}/keys`: a new secret key of `environment`, its secret in this answer and no other.

        `name`, `reason`, `tag` and `role` are the key's metadata, all four required by the front: the front records them in the key's
        begin act, signs the key as its own agent and gives that agent the grants its role permits. `tag` is one of `person`, `agent`,
        `background work`, `service` or the developer's own; `role` is one of `read`, `write`, `read-write`, `deploy`, `admin`, `erase`
        (never alone) or the developer's own. `developer` is the one who holds the product's keys; another is refused JG1539.
        """
        body: NewKeyBody = {"developer": developer, "environment": environment, "name": name, "reason": reason, "tag": tag, "role": role}
        return issued_key_of(await self._front.portal(NEW_KEY, path_of(NEW_KEY, {"product": product}), self._portal, self._ids.action, json.dumps(body)))

    async def end_key(self, product: Id, key: Id, developer: Id) -> ListedKey:
        """`POST /v1/platform/products/{product}/keys/{key}/end`: the key `key` of the product ended on the order of `developer`, as the keys list shows it."""
        body: EndKeyBody = {"developer": developer}
        target = path_of(END_KEY, {"product": product, "key": key})
        return listed_key_of(await self._front.portal(END_KEY, target, self._portal, self._ids.action, json.dumps(body)))

    async def add_live(self, product: Id, developer: Id, wall: Id) -> LiveAdded:
        """`POST /v1/platform/products/{product}/live`: the live wall of a product made without one."""
        body: LiveBody = {"developer": developer, "live": {"wall": wall}}
        fields = await self._front.portal(PRODUCT_LIVE, path_of(PRODUCT_LIVE, {"product": product}), self._portal, self._ids.action, json.dumps(body))
        return LiveAdded(parse_id(fields.text("product")), parse_id(fields.text("live_wall")), parse_id(fields.text("founding")))

    async def add_member(self, product: Id, developer: Id, sandbox: Id) -> MemberAdded:
        """`POST /v1/platform/products/{product}/members`: a developer joins a product and their sandbox wall is founded."""
        body: MemberBody = {"developer": developer, "sandbox": {"wall": sandbox}}
        fields = await self._front.portal(PRODUCT_MEMBERS, path_of(PRODUCT_MEMBERS, {"product": product}), self._portal, self._ids.action, json.dumps(body))
        return MemberAdded(
            parse_id(fields.text("product")), parse_id(fields.text("developer")), parse_id(fields.text("sandbox_wall")), parse_id(fields.text("founding"))
        )

    async def delete_product(self, product: Id, developer: Id) -> ProductDeleted:
        """`POST /v1/platform/products/{product}/delete` (contract 17, ADR 0011): the owner of the product's organization closes the product.

        Its body is the contract's `DeleteBody`, the ordering developer alone. Every key of the product's walls ends (JG409 after) and its
        walls are kept. A developer who is not the owner is refused JG1576, a product closing or closed is refused JG1577 by the key, live
        wall and member routes, and a product with a wall founded by the developer's own key JG1578 before any act. A delete sent again
        answers the same.
        """
        body: DeleteBody = {"developer": developer}
        return product_deleted_of(await self._front.portal(PRODUCT_DELETE, path_of(PRODUCT_DELETE, {"product": product}), self._portal, self._ids.action, json.dumps(body)))

    async def start_invited_developer(self, organization: Id, account: str, developer: Id | None = None) -> DeveloperInvited:
        """`POST /v1/platform/organizations/{organization}/developers`: a person invited to `organization` starts as a developer who joins it.

        They have no organization of their own and own nothing. `developer` is their id when the platform wall issued one already: the same
        request sent again under it finishes what a stopped one left and is answered the same. Left out, the front issues the id.
        """
        body: InvitedDeveloperBody = {"account": account}
        if developer is not None:
            body["developer"] = developer
        target = path_of(INVITED_DEVELOPER, {"organization": organization})
        return developer_invited_of(await self._front.portal(INVITED_DEVELOPER, target, self._portal, self._ids.action, json.dumps(body)))

    async def rename_product(self, product: Id, developer: Id, name: str) -> ProductRenamed:
        """`POST /v1/platform/products/{product}/rename`: the product's name stated anew on the order of `developer`, its organization's owner."""
        body: RenameProductBody = {"developer": developer, "name": name}
        target = path_of(PRODUCT_RENAME, {"product": product})
        return product_renamed_of(await self._front.portal(PRODUCT_RENAME, target, self._portal, self._ids.action, json.dumps(body)))

    async def stop_product(self, product: Id, developer: Id) -> ProductStopped:
        """`POST /v1/platform/products/{product}/stop` (ADR 0017): the product stopped on the order of `developer`, its organization's owner.

        Every write to its walls is refused after it; its walls, their record and its keys stay. A product stopped already is answered the same.
        """
        body: StopProductBody = {"developer": developer}
        target = path_of(PRODUCT_STOP, {"product": product})
        return product_stopped_of(await self._front.portal(PRODUCT_STOP, target, self._portal, self._ids.action, json.dumps(body)))

    async def restore_product(self, product: Id, developer: Id) -> ProductRestored:
        """`POST /v1/platform/products/{product}/restore` (ADR 0017): the product in use again on the order of `developer`, its organization's owner.

        Its old keys stay ended; the new keys' secrets are in this answer and no other. An active product is refused JG1624, so an answer
        that was lost is made good with `new_key`, never by a second restore.
        """
        body: RestoreProductBody = {"developer": developer}
        target = path_of(PRODUCT_RESTORE, {"product": product})
        return product_restored_of(await self._front.portal(PRODUCT_RESTORE, target, self._portal, self._ids.action, json.dumps(body)))

    async def remove_member(self, product: Id, member: Id, developer: Id) -> MemberRemoved:
        """`POST /v1/platform/products/{product}/members/{member}/remove`: `member` removed on the order of `developer`, the organization's owner.

        Every write to the member's sandbox walls is refused after it and their keys end (JG409 after); the walls are kept. A member removed
        already is answered the same.
        """
        body: RemoveMemberBody = {"developer": developer}
        target = path_of(PRODUCT_MEMBER_REMOVE, {"product": product, "member": member})
        return member_removed_of(await self._front.portal(PRODUCT_MEMBER_REMOVE, target, self._portal, self._ids.action, json.dumps(body)))

    async def admin_stop_product(self, product: Id, admin: Id, reason: str) -> ProductStopped:
        """`POST /v1/platform/products/{product}/admin/stop` (ADR 0017): the product stopped on the order of the platform's administration.

        `admin` is the administrator who orders it and `reason` why; both are recorded with the act. The contract lets an admin console
        older than the field leave `admin` out; this call always names the administrator.
        """
        body: AdminStopProductBody = {"admin": admin, "reason": reason}
        target = path_of(PRODUCT_ADMIN_STOP, {"product": product})
        return product_stopped_of(await self._front.portal(PRODUCT_ADMIN_STOP, target, self._portal, self._ids.action, json.dumps(body)))

    async def admin_restore_product(self, product: Id, admin: Id, reason: str) -> ProductRestored:
        """`POST /v1/platform/products/{product}/admin/restore` (ADR 0017): the product in use again on the administration's order.

        `admin` and `reason` are recorded as `admin_stop_product` records them; the new keys' secrets are in this answer and no other.
        """
        body: AdminRestoreProductBody = {"admin": admin, "reason": reason}
        target = path_of(PRODUCT_ADMIN_RESTORE, {"product": product})
        return product_restored_of(await self._front.portal(PRODUCT_ADMIN_RESTORE, target, self._portal, self._ids.action, json.dumps(body)))

    async def admin_delete_product(self, product: Id, admin: Id, reason: str) -> ProductDeleted:
        """`POST /v1/platform/products/{product}/admin/delete` (ADR 0017): the product closed on the administration's order, its walls kept.

        `admin` and `reason` are recorded as `admin_stop_product` records them.
        """
        body: AdminDeleteProductBody = {"admin": admin, "reason": reason}
        target = path_of(PRODUCT_ADMIN_DELETE, {"product": product})
        return product_deleted_of(await self._front.portal(PRODUCT_ADMIN_DELETE, target, self._portal, self._ids.action, json.dumps(body)))

    async def admin_rollback_product(self, product: Id, admin: Id, reason: str) -> ProductRolledBack:
        """`POST /v1/platform/products/{product}/admin/rollback`: the product's environment walls moved to the prior version of every kind they carry.

        `admin` and `reason` are recorded as `admin_stop_product` records them. The order is refused until the sealer has signed the versions
        it declares; the same order sent again finds them and finishes.
        """
        body: AdminRollbackProductBody = {"admin": admin, "reason": reason}
        target = path_of(PRODUCT_ADMIN_ROLLBACK, {"product": product})
        return product_rolled_back_of(await self._front.portal(PRODUCT_ADMIN_ROLLBACK, target, self._portal, self._ids.action, json.dumps(body)))

    async def add_member_when_sealed(self, product: Id, developer: Id, sandbox: Id, interval: float = SEALER_INTERVAL_SECONDS, timeout: float = SEALER_TIMEOUT_SECONDS) -> MemberOutcome:
        """Joins a developer, asking again every `interval` seconds, at most `timeout / interval` times, while the front refuses.

        A sandbox wall is founded under the project once the sealer has signed the project's Agent kind, so a first call can be refused for
        that alone. Every refusal is retried and the last one is the outcome's: nothing here decides which refusal is the sealer's.
        """
        calls = max(1, round(timeout / interval))
        for call in range(1, calls):
            try:
                return MemberJoined(await self.add_member(product, developer, sandbox), call)
            except SregRefusal:
                await self._front.wait(interval)
        try:
            return MemberJoined(await self.add_member(product, developer, sandbox), calls)
        except SregRefusal as refusal:
            return MemberRefusedAfterWaiting(refusal, calls)

    async def products_of(self, organization: Id) -> ProductList:
        """`GET /v1/platform/products?organization={id}`: every product the organization holds."""
        target = f"{path_of(PRODUCTS_OF, {})}?{ORGANIZATION_QUERY}={organization}"
        fields = await self._front.portal(PRODUCTS_OF, target, self._portal, self._ids.action, None)
        listed = tuple(
            ProductListed(
                parse_id(each.text("product")),
                _stated(each.object("name")),
                _stated(each.object("project_wall")),
                _stated(each.object("live_wall")),
            )
            for each in fields.entries("products")
        )
        return ProductList(parse_id(fields.text("organization")), listed)

    async def keys_of(self, product: Id) -> KeyList:
        """`GET /v1/platform/products/{product}/keys`: every key the product's project wall holds, standing or ended, with no secret."""
        return key_list_of(await self._front.portal(KEYS_OF, path_of(KEYS_OF, {"product": product}), self._portal, self._ids.action, None))

    async def telemetry(self) -> Telemetry:
        """`GET /v1/platform/telemetry`: the requests the front answered since it started, wall by wall."""
        return telemetry_of(await self._front.portal(PLATFORM_TELEMETRY, path_of(PLATFORM_TELEMETRY, {}), self._portal, self._ids.action, None))

    async def operations(self, since: str, until: str, limit: int | None = None, after: str | None = None) -> PlatformOperations:
        """`GET /v1/platform/operations?from={since}&to={until}`: the acts of one page of the front's environments in a window.

        Each end is a UTC second, `YYYY-MM-DDTHH:MM:SSZ`, and is included. `limit` is how many environments the page holds, 1 to 100, the
        front's own 20 when it is not named; `after` is the `next` of the page before, asked with the same window.
        """
        query = query_of(("from", since), ("to", until), ("limit", None if limit is None else str(limit)), ("after", after))
        target = target_of(path_of(PLATFORM_OPERATIONS, {}), query)
        return platform_operations_of(await self._front.portal(PLATFORM_OPERATIONS, target, self._portal, self._ids.action, None))


class Platform:
    """The platform's routes, signed by the portal's key: each call of `PlatformCalls`, run to its end on the calling thread."""

    def __init__(self, front: Front, portal: Signer, ids: PlatformIds) -> None:
        self._calls = PlatformCalls(front._calls, portal, ids)

    issue_wall = blocking(PlatformCalls.issue_wall)
    found_wall = blocking(PlatformCalls.found_wall)
    start_developer = blocking(PlatformCalls.start_developer)
    add_product = blocking(PlatformCalls.add_product)
    new_key = blocking(PlatformCalls.new_key)
    end_key = blocking(PlatformCalls.end_key)
    add_live = blocking(PlatformCalls.add_live)
    add_member = blocking(PlatformCalls.add_member)
    delete_product = blocking(PlatformCalls.delete_product)
    start_invited_developer = blocking(PlatformCalls.start_invited_developer)
    rename_product = blocking(PlatformCalls.rename_product)
    stop_product = blocking(PlatformCalls.stop_product)
    restore_product = blocking(PlatformCalls.restore_product)
    remove_member = blocking(PlatformCalls.remove_member)
    admin_stop_product = blocking(PlatformCalls.admin_stop_product)
    admin_restore_product = blocking(PlatformCalls.admin_restore_product)
    admin_delete_product = blocking(PlatformCalls.admin_delete_product)
    admin_rollback_product = blocking(PlatformCalls.admin_rollback_product)
    add_member_when_sealed = blocking(PlatformCalls.add_member_when_sealed)
    products_of = blocking(PlatformCalls.products_of)
    keys_of = blocking(PlatformCalls.keys_of)
    telemetry = blocking(PlatformCalls.telemetry)
    operations = blocking(PlatformCalls.operations)


def platform(url: str, portal_key: KeyFile, client: httpx.Client | None = None) -> Platform:
    """The platform of the front at `url`, signed by the portal's key; the platform's ids are asked of the front once."""
    front = Front(url, client)
    ids = front.platform_ids()
    return Platform(front, portal_signer(portal_key, ids), ids)
