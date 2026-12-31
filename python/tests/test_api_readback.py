"""The API and readback root fixes: names on deployed declarations, a start's id from the act answer, and validation through
the engine's one definitions compiler (report gaps)."""

from __future__ import annotations

import httpx
import pytest

import sysregister
from sysregister.body import body_hash
from sysregister.developer import Done
from sysregister.errors import AtLine, SregRefusal
from sysregister.ids import issue_id
from sysregister.names import attribute_of
from sysregister.octets import from_base64, to_base64
from sysregister.wire import Asked, deploy_hash, read_hash

from .test_developer import (
    DEFINITIONS,
    ENV_WALL,
    KEY,
    PROJECT_AGENT,
    SECRET_TEXT,
    WALL,
    DeployFront,
    connect as connect_deploy,
    deploy_answer,
    header_proof,
    json_of,
    place_answer,
    proof_holds,
    proofs,
)


class Front:
    """A fake front that answers place, deploy and both act routes, with the act answer's units and started fields."""

    def __init__(self, deploy_status: int = 200, deploy_answer_body: dict[str, object] | None = None) -> None:
        self.seen: list[httpx.Request] = []
        self.bodies: list[dict[str, object]] = []
        self.started: list[str] = []
        self.deploy_status = deploy_status
        self.deploy_answer = deploy_answer_body or {
            "project": WALL,
            "wall": ENV_WALL,
            "environment": "sandbox",
            "applied": [],
            "sealing": [],
            "next": [],
            "done": False,
        }

    def __call__(self, request: httpx.Request) -> httpx.Response:
        self.seen.append(request)
        path = request.url.path
        if request.method == "GET" and path == f"/v1/keys/{KEY}/place":
            proof_holds(header_proof(request), WALL, read_hash(Asked.PLACE, KEY), agent=KEY)
            return httpx.Response(200, json=place_answer())
        if request.method == "POST" and path == f"/v1/walls/{WALL}/deploy":
            body = json_of(request)
            self.bodies.append(body)
            proof_holds(proofs(body["project_proof"]), WALL, deploy_hash(WALL, "sandbox"), agent=PROJECT_AGENT)
            return httpx.Response(self.deploy_status, json=self.deploy_answer)
        if request.method == "POST" and path == f"/v1/walls/{ENV_WALL}/acts/named":
            body = json_of(request)
            text = str(body["body"]).replace('"kind":"Note"', '"kind":"Note","version":1')
            return httpx.Response(200, json={"body": text, "hash": to_base64(body_hash(text))})
        if request.method == "POST" and path == f"/v1/walls/{ENV_WALL}/acts":
            unit = issue_id()
            self.started.append(unit)
            return httpx.Response(200, json={"outcome": "applied", "transaction": issue_id(), "time": 7, "units": [unit], "started": [unit]})
        return httpx.Response(404, json={"code": "JG0404"})


def connect(front: Front) -> sysregister.Sreg:
    return sysregister.sreg(url="http://front.test", secret_key=SECRET_TEXT, definitions=DEFINITIONS, client=httpx.Client(transport=httpx.MockTransport(front)))


def test_a_start_reads_its_unit_from_the_act_answer_and_sends_no_unit_list() -> None:
    front = Front()
    started = connect(front).kind("Note").start({"status": "draft", "price": 500})
    assert [(each.method, each.url.path) for each in front.seen] == [
        ("GET", f"/v1/keys/{KEY}/place"),
        ("POST", f"/v1/walls/{ENV_WALL}/acts/named"),
        ("POST", f"/v1/walls/{ENV_WALL}/acts"),
    ]
    assert started.unit == front.started[0] and started.time == 7


def test_deploy_declare_facts_states_each_facts_name_in_the_signed_command() -> None:
    status = attribute_of(WALL, "status")
    step = {"act": "declare_facts", "wall": ENV_WALL, "project": WALL, "reason": "declares the facts", "attributes": [status]}
    front = DeployFront([(200, deploy_answer(next=[step])), (200, deploy_answer(done=True))])
    deployed = connect_deploy(front).deploy(DEFINITIONS, "sandbox", "the first release")
    assert isinstance(deployed, Done) and deployed.calls == 2
    first, second = front.bodies
    assert first["acts"] == []
    [act] = second["acts"]
    command = from_base64(str(act["command"]))
    assert b"status" in command


def test_validation_uses_the_deploy_route_with_no_acts_and_returns_the_compiled_definitions() -> None:
    front = Front()
    defined = connect(front).validate_definitions(DEFINITIONS)
    assert [kind.name for kind in defined.kinds] == ["Note"]
    [body] = front.bodies
    assert body["definitions"] == DEFINITIONS and body["acts"] == [] and body["ends_kinds"] is False
    assert any(each.url.path.endswith("/deploy") for each in front.seen)


def test_validation_throws_the_engine_refusal_with_its_code_line_and_field() -> None:
    refused = {"code": "JG1281", "says": "A step names a unit no earlier step makes.", "next": "Name a unit parameter or an earlier start.", "line": 4, "field": "kinds.Book.steps"}
    front = Front(400, refused)
    with pytest.raises(SregRefusal) as raised:
        connect(front).validate_definitions(DEFINITIONS)
    assert raised.value.code == "JG1281" and raised.value.place == AtLine(4, "kinds.Book.steps")
