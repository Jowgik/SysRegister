"""Makes a self-hosted engine's one product, with its keys, its sandbox and its live wall, through the front's own routes. scripts/selfhost/up.sh runs it.

    found.py <the front's URL> <the operator's key file> <the product's file> <the product's name>

A product is made with no secret key (crates/serve/src/platform/product.rs), so each key of `KEYS` is ordered on the keys route, with its
name, reason, tag and role. The front shows a secret in the answer to its order alone: all four are printed together, and written to no file.

The product's file holds the ids alone and is written once the keys are printed, so a file that is there means the keys were shown. A run
that stopped before it makes a new product the next time, and one that stopped after it, before both walls were founded, is finished by the
same two calls, which the front answers again for the same walls.
"""

from __future__ import annotations

import json
import sys
from dataclasses import asdict, dataclass
from pathlib import Path

from sysregister import KeyFile
from sysregister.bodies import NewKeyBody, Target
from sysregister.claim import Signer
from sysregister.client import Front
from sysregister.ids import Id, parse_id
from sysregister.key import Place
from sysregister.platform import MemberJoined, Platform
from sysregister.wire import NEW_KEY, path_of


@dataclass(frozen=True)
class InstallKey:
    """A key the install orders: the environment it signs in, its role, and the name and reason its begin act records."""

    environment: Target
    role: str
    name: str
    reason: str

    def body(self, developer: Id) -> NewKeyBody:
        return {"developer": developer, "environment": self.environment, "name": self.name, "reason": self.reason, "tag": "service", "role": self.role}


# A deploy key declares and ends kinds and reads and writes no unit; a read-write key reads and writes units and declares nothing
# (crates/engine/src/grant/role_operations.rs). So each environment has one of each.
KEYS = (
    InstallKey("sandbox", "deploy", "the install's deploy key", "made by the self-host install to deploy definitions to the sandbox"),
    InstallKey("sandbox", "read-write", "the app's key", "made by the self-host install for the app to read and write in the sandbox"),
    InstallKey("production", "deploy", "the install's deploy key", "made by the self-host install to deploy definitions to production"),
    InstallKey("production", "read-write", "the app's key", "made by the self-host install for the app to read and write in production"),
)


@dataclass(frozen=True)
class Product:
    """The product and its walls, by id, and whether both walls were founded."""

    name: str
    developer: Id
    product: Id
    project_wall: Id
    live_wall: Id
    sandbox_wall: Id
    founded: bool

    def write(self, path: Path) -> None:
        path.write_text(json.dumps(asdict(self), indent=2) + "\n", encoding="utf-8")

    @staticmethod
    def read(path: Path) -> Product:
        held = json.loads(path.read_text(encoding="utf-8"))
        ids = {each: parse_id(held[each]) for each in ("developer", "product", "project_wall", "live_wall", "sandbox_wall")}
        return Product(name=held["name"], founded=held["founded"], **ids)


def ordered(front: Front, portal: Signer, action: Id, product: Product, key: InstallKey) -> str:
    """The secret of `key`, ordered on the keys route.

    Asked of the front itself, not by Platform.new_key: that reads the secret into a key that never shows its text again.
    """
    body = json.dumps(key.body(product.developer))
    return front.portal(NEW_KEY, path_of(NEW_KEY, {"product": product.product}), portal, action, body).text("secret")


def made(front: Front, platform: Platform, portal: Signer, action: Id, name: str, path: Path) -> Product:
    """The product made with its project wall, its keys ordered and printed, then its file written."""
    started = platform.start_developer("self-host", name)
    project, live, sandbox = platform.issue_wall("live"), platform.issue_wall("live"), platform.issue_wall("sandbox")
    answer = platform.add_product(started.developer, started.organization, name, project)
    product = Product(name, started.developer, answer.product, project, live, sandbox, founded=False)
    # Ordered before the sandbox and live walls are founded: each founding begins the keys of its environment that stand.
    secrets = [(key, ordered(front, portal, action, product, key)) for key in KEYS]
    print("The product's four secret keys, shown this once. Keep them now:")
    for key, secret in secrets:
        label = f"{key.environment} {key.role} key"
        print(f"  {label:<25}  {secret}")
    sys.stdout.flush()
    product.write(path)
    return product


def main() -> int:
    url, key_file, product_file, name = sys.argv[1:]
    path = Path(product_file)
    front = Front(url)
    ids = front.platform_ids()
    operator = KeyFile.parse("the operator's key file", Path(key_file).read_text(encoding="utf-8"))
    portal = Signer(operator.key, Place(ids.wall, ids.origin, ids.key, ids.agent))
    platform = Platform(front, portal, ids)

    product = Product.read(path) if path.is_file() else made(front, platform, portal, ids.action, name, path)
    if product.founded:
        print(f"The product {product.name} ({product.product}) is there already.")
        return 0
    # A wall is founded under the project once the sealer has signed the project's kinds; the live wall needs no second wait.
    joined = platform.add_member_when_sealed(product.product, product.developer, product.sandbox_wall)
    if not isinstance(joined, MemberJoined):
        print(f"found: the sandbox wall was refused {joined.refusal.code} for {joined.calls} calls; run up.sh again to finish", file=sys.stderr)
        return 1
    platform.add_live(product.product, product.developer, product.live_wall)
    Product(product.name, product.developer, product.product, product.project_wall, product.live_wall, product.sandbox_wall, founded=True).write(path)
    print(f"The product {product.name} ({product.product}) has its sandbox wall and its live wall.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
