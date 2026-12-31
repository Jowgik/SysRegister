"""The words and numbers more than one module reads, each once: the version of the Agent kind, and the environment an answer names. The
definitions file's own words are `_definition_words`, made from the engine's types."""

from __future__ import annotations

from typing import Final, Literal

from .bodies import Target
from .errors import WireError

ComparisonWord = Literal["exact", "ignoring_case"]
"""How a fact is held unique, as the file writes it. Written here by hand: the engine closes these words by a match on text
(crates/unit/src/unique/comparison.rs `Comparison::named`), so no type of the file lists them."""

COMPARISON_WORDS: Final[tuple[ComparisonWord, ...]] = ("exact", "ignoring_case")

AGENT_KIND_VERSION = 1
"""The version of the Agent kind a founding carries, which every agent started after it is under."""


def target_of(text: str, where: str) -> Target:
    """The environment an answer names: sandbox or production, any other text refused."""
    match text:
        case "sandbox" | "production":
            return text
    raise WireError(where, f"environment {text!r} is neither sandbox nor production")
