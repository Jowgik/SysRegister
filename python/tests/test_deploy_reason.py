"""The developer states why a deploy changes the definitions (design.md 4.7): every call carries the reason, the act that moves the end of a
deprecated kind is signed with it, and the deploys list shows each update with its tag and its reason."""

from __future__ import annotations

import pytest

from sysregister.answers import DeployRow, KindUpdate, deploy_list_of
from sysregister.developer import Done
from sysregister.errors import WireError
from sysregister.fields import Fields, Json
from sysregister.ids import issue_id
from sysregister.octets import from_base64

from .test_developer import DEFINITIONS, ENV_WALL, DeployFront, connect, deploy_answer

WHY = "nobody writes memos"


def test_every_call_of_a_deploy_carries_its_reason_and_the_moved_end_is_signed_with_it() -> None:
    held = {"left_out": [], "ending": [{"kind": "Memo", "life": "deprecated", "ends": 5}]}
    moved = {"left_out": [], "ending": [{"kind": "Memo", "life": "deprecated", "ends": 9}]}
    front = DeployFront([(200, deploy_answer(done=True, kind_ends=held)), (200, deploy_answer(done=True, kind_ends=moved))])
    outcome = connect(front).deploy(DEFINITIONS, "sandbox", WHY, ends={"Memo": 9})
    assert isinstance(outcome, Done) and outcome.calls == 2
    assert [body["reason"] for body in front.bodies] == [WHY, WHY]
    acts = front.bodies[1]["acts"]
    assert isinstance(acts, list)
    [act] = acts
    assert WHY.encode() in from_base64(act["command"])


def listed(updates: list[Json] | None) -> DeployRow:
    """The one row of a deploys list whose act makes `updates`, none as a front of before answers it."""
    row: dict[str, Json] = {"transaction": issue_id(), "at": "2026-12-29T05:00:00Z", "agent": issue_id(), "outcome": "applied", "code": None, "says": None, "next": None}
    if updates is not None:
        row["updates"] = updates
    [only] = deploy_list_of(Fields("a deploys list", {"wall": ENV_WALL, "deploys": [row]})).deploys
    return only


def test_the_deploys_list_shows_each_update_with_its_tag_and_its_reason() -> None:
    rolled = listed([{"tag": "rollback", "kind": "Memo", "version": 3, "restores": 1, "reason": WHY}])
    assert rolled.updates == (KindUpdate("rollback", "Memo", 3, 1, None, WHY),)
    unstated = listed([{"tag": "deprecated", "kind": "Memo", "reason": None}])
    assert unstated.updates == (KindUpdate("deprecated", "Memo", None, None, None, None),)
    assert listed(None).updates is None
    with pytest.raises(WireError):
        listed([{"tag": "undone", "kind": "Memo", "reason": WHY}])
