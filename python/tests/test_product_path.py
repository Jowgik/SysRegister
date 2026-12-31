"""A wall's path under its product (contract 28): once the key's place names the product, every call of the wall goes to
`/v1/products/{product}/walls/{wall}/...` with the product in `x-sreg-product`; a place that names none, as a front of contract 27
answers, leaves the wall on the path that contract gave it, with no such header."""

from __future__ import annotations

import base64

import httpx
import pytest

import sysregister
from sysregister.ids import Id, id_bytes, issue_id
from sysregister.secretkey import SECRET_PREFIX
from sysregister.wire import FOUNDING, HEADS, PRODUCT_HEADER, PRODUCT_MEMBERS, path_of, product_header

WALL, ORIGIN, KEY, ENV_WALL, PRODUCT = issue_id(), issue_id(), issue_id(), issue_id(), issue_id()
SECRET_TEXT = SECRET_PREFIX + base64.urlsafe_b64encode(bytes(range(1, 33)) + id_bytes(WALL) + id_bytes(ORIGIN) + id_bytes(KEY)).decode("ascii").rstrip("=")


def read_through(named: dict[str, Id]) -> httpx.Request:
    """The read a client sends to a front whose place answer holds `named` beside what contract 27 answers."""
    unit = issue_id()
    seen: list[httpx.Request] = []

    def front(request: httpx.Request) -> httpx.Response:
        seen.append(request)
        if request.url.path == f"/v1/keys/{KEY}/place":
            place = {
                "key": KEY,
                "name": "jk_key_test_abcdefghijklmnopqrstuvwx",
                "environment": "sandbox",
                "origin": ORIGIN,
                "project": {"wall": WALL, "agent": issue_id()},
                "environment_wall": {"wall": ENV_WALL, "agent": issue_id()},
                "key_name": "jk_key_test_abcdefghijklmnopqrstuvwx",
                "reason": None,
                "tag": None,
                "role": None,
                **named,
            }
            return httpx.Response(200, json=place)
        return httpx.Response(200, json={"unit": unit, "facts": []})

    client = httpx.Client(transport=httpx.MockTransport(front))
    assert sysregister.sreg(url="http://front.test", secret_key=SECRET_TEXT, client=client).facts(unit).unit == unit
    assert len(seen) == 2 and PRODUCT_HEADER not in seen[0].headers
    return seen[1]


def test_a_wall_whose_place_names_its_product_is_asked_for_under_the_product_and_names_it_in_the_header() -> None:
    read = read_through({"product": PRODUCT})
    assert (read.url.path, read.headers.get(PRODUCT_HEADER)) == (f"/v1/products/{PRODUCT}/walls/{ENV_WALL}/reads", PRODUCT)


def test_a_wall_whose_place_names_no_product_is_asked_for_by_contract_27s_path_with_no_header() -> None:
    read = read_through({})
    assert (read.url.path, read.headers.get(PRODUCT_HEADER)) == (f"/v1/walls/{ENV_WALL}/reads", None)


@pytest.mark.parametrize(
    ("path", "header"),
    [
        (path_of(HEADS, {"product": "p", "wall": "w", "number": "7"}), {PRODUCT_HEADER: "p"}),
        (path_of(HEADS, {"wall": "w", "number": "7"}), {}),
        (path_of(FOUNDING, {"wall": "w"}), {}),
        (path_of(PRODUCT_MEMBERS, {"product": "p"}), {}),
    ],
)
def test_the_header_names_the_product_of_a_wall_path_alone(path: str, header: dict[str, str]) -> None:
    assert product_header(path) == header
