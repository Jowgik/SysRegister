"""The request bodies both SDKs hold are the ones docs/contract.json makes (sdk/python/scripts/routes.py): every route that shows a body's
schema has its type, each type holds that schema's fields, and a contract or a committed file that differs is named, never passed over.
"""

from __future__ import annotations

import copy
import importlib.util
import json
import sys
from pathlib import Path
from types import ModuleType
from typing import Any

import pytest

from sysregister import bodies

ROOT = Path(__file__).resolve().parents[3]


def loaded() -> ModuleType:
    spec = importlib.util.spec_from_file_location("sdk_routes", ROOT / "sdk" / "python" / "scripts" / "routes.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


GENERATOR = loaded()
CONTRACT: dict[str, Any] = json.loads((ROOT / "docs" / "contract.json").read_text(encoding="utf-8"))


def changed(route: str) -> tuple[dict[str, Any], dict[str, Any]]:
    """A copy of the contract, and the body of its route `route` to change."""
    contract = copy.deepcopy(CONTRACT)
    [body] = [each["body"] for each in contract["routes"] if f"{each['method']} {each['path']}" == route]
    return contract, body


def test_the_committed_bodies_are_the_text_the_contract_makes() -> None:
    assert GENERATOR.body_faults() == []


def test_every_body_the_contract_shows_a_schema_of_has_a_type_holding_exactly_its_fields() -> None:
    shown = 0
    for route in CONTRACT["routes"]:
        body = route.get("body")
        if not isinstance(body, dict):
            continue
        shown += 1
        name = GENERATOR.NAMES[f"{route['method']} {route['path']}"][0]
        forms = {f"{name}.{number}": form for number, form in enumerate(body["one_of"])} if "one_of" in body else {name: body}
        for place, fields in forms.items():
            named = GENERATOR.BODIES[place].name if place in GENERATOR.BODIES else name[:1].upper() + name[1:] + "Body"
            made = getattr(bodies, named)
            absent = {field for field, schema in fields.items() if schema.get("optional") is True or schema.get("nullable") is True}
            assert made.__optional_keys__ == absent, named
            assert made.__required_keys__ == set(fields) - absent, named
    assert shown == sum(1 for each in CONTRACT["routes"] if "body" in each) - 1, "every body but the graph's, which the contract shows in words"


def test_a_field_the_contract_adds_reaches_both_sdks_text() -> None:
    contract, body = changed("POST /v1/platform/products/{product}/stop")
    body["why"] = {"type": "text", "holds": "why it is stopped", "optional": True}
    text = json.dumps(contract)
    assert "readonly why?: string;" in GENERATOR.typescript_bodies(text)
    assert "    why: NotRequired[str]" in GENERATOR.python_bodies(text)


def test_the_check_names_a_committed_file_that_is_not_the_contracts_text(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    contract, body = changed("POST /v1/platform/products/{product}/live")
    del body["second_factor"]
    planted = tmp_path / "contract.json"
    planted.write_text(json.dumps(contract), encoding="utf-8")
    monkeypatch.setattr(GENERATOR, "CONTRACT", planted)
    assert GENERATOR.body_faults() == [
        "sdk/typescript/src/bodies.ts is not the request bodies docs/contract.json makes (sdk/python/scripts/routes.py)",
        "sdk/python/src/sysregister/bodies.py is not the request bodies docs/contract.json makes (sdk/python/scripts/routes.py)",
    ]
    assert GENERATOR.main(["check", "bodies"]) == 1


def test_a_body_the_generator_cannot_write_is_refused_by_its_place() -> None:
    contract, body = changed("POST /v1/walls")
    body["environment"]["holds"] = "an environment's name"
    with pytest.raises(GENERATOR.Unwritable, match="organizations.environment: routes.py names the word sandbox"):
        GENERATOR.python_bodies(json.dumps(contract))

    contract, body = changed("POST /v1/walls")
    body["extra"] = {"type": "json", "holds": "anything"}
    with pytest.raises(GENERATOR.Unwritable, match="IssueBody.extra: the generator writes no json in a body"):
        GENERATOR.python_bodies(json.dumps(contract))

    contract, body = changed("POST /v1/products/{product}/walls/{wall}/effects/confirm")
    body["more"] = {"type": "id"}
    with pytest.raises(GENERATOR.Unwritable, match="two bodies are named EffectBody"):
        GENERATOR.python_bodies(json.dumps(contract))
