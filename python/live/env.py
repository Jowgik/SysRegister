"""What the tests that meet a front share: the front's URL and the portal's key file from the environment of scripts/test.sh (a run without
them fails, naming the variable), and one product made once for the module that asks for it."""

from __future__ import annotations

import os
import time
from dataclasses import dataclass
from pathlib import Path

import sysregister
from sysregister.ids import Id
from sysregister.platform import IssuedKey, MemberJoined, Platform, ProductKeys

SALE = (
    '{"kinds":[{"name":"Sale","atom":"entity","access":"open","state":"status","first":"open","steps":[{"from":"open","to":"paid"}],'
    '"facts":[{"name":"status","sensitive":false,"required":true,"limits":{"type":"text","shortest":1,"longest":8,"format":["letter"],"choices":"any"}}]}]}'
)


def need(name: str) -> str:
    """The environment variable `name`; a run without it fails, naming the variable."""
    found = os.environ.get(name)
    if found is None or found == "":
        raise RuntimeError(f"{name} is not set: run these tests with sdk/python/scripts/test.sh, which starts the front they meet")
    return found


def pause() -> None:
    """The run's front limits the requests a second of a sandbox key (sdk/python/scripts/test.sh, `SREG_SANDBOX_REQUESTS_A_SECOND`; JG1508 past
    it): one call of the client is several requests, so a test lets a second pass between calls and meets the limit by waiting, not by a retry the client does not make."""
    time.sleep(1.2)


def front_url() -> str:
    return need("JOWGIK_FRONT_URL")


def portal() -> Platform:
    """The platform of the front under test, signed by the portal's key the run made."""
    text = Path(need("JOWGIK_PORTAL_KEY_FILE")).read_text(encoding="utf-8")
    return sysregister.platform(front_url(), sysregister.KeyFile.parse("the portal's key file", text))


@dataclass(frozen=True)
class Product:
    """A product made through the front: its developer, its keys, its project and its sandbox wall."""

    platform: Platform
    developer: Id
    organization: Id
    product: Id
    project: Id
    sandbox_wall: Id
    keys: ProductKeys


def made_product(account: str) -> Product:
    """A developer started and a product made with its project wall and its sandbox wall, the front founding both; each environment's
    secret key is then made on the keys route with its metadata."""
    platform = portal()
    started = platform.start_developer(account, "Live Inc")
    project = platform.issue_wall("live")
    sandbox = platform.issue_wall("sandbox")
    made = platform.add_product(started.developer, started.organization, "Live", project)
    joined = platform.add_member_when_sealed(made.product, started.developer, sandbox)
    if not isinstance(joined, MemberJoined):
        raise RuntimeError(f"the sandbox wall was not founded: {joined.refusal.code}")
    sandbox_key: IssuedKey = platform.new_key(made.product, started.developer, "sandbox", "sandbox service", "live tests", "service", "read-write")
    production_key: IssuedKey = platform.new_key(made.product, started.developer, "production", "production service", "live tests", "service", "read-write")
    return Product(platform, started.developer, started.organization, made.product, project, sandbox, ProductKeys(sandbox_key, production_key))
