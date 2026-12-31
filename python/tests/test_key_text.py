"""The text of a key made on the keys route: given once, to be saved, and shown by nothing after."""

from __future__ import annotations

import pytest

from sysregister import KeyTextTaken
from sysregister.secretkey import SECRET_PREFIX

from .test_platform import DEVELOPER, PRODUCT, SANDBOX_KEY, SANDBOX_SECRET, Front, portal


def test_a_key_mades_text_is_taken_once_and_no_later_call_or_repr_shows_it() -> None:
    issued = portal(Front()).new_key(PRODUCT, DEVELOPER, "sandbox", "sandbox service", "a test key", "service", "read-write")
    before = repr(issued)
    assert issued.text.take() == SANDBOX_SECRET
    with pytest.raises(KeyTextTaken) as taken:
        issued.text.take()
    assert SANDBOX_SECRET[len(SECRET_PREFIX) :] not in before + repr(issued) + repr(issued.text) + str(taken.value)
    assert issued.secret.key_id == SANDBOX_KEY
