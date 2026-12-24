"""Made by crates/contract/src/sdk_words.rs from the types that read the definitions file: never edited by hand.

Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.
"""

from __future__ import annotations

from enum import IntEnum
from typing import Final, Literal

AtomWord = Literal["entity", "agent", "membership", "operation", "transaction", "trigger"]
"""The atoms a kind is of."""

ATOM_WORDS: Final[tuple[AtomWord, ...]] = ("entity", "agent", "membership", "operation", "transaction", "trigger")

AccessWord = Literal["open", "closed"]
"""Whether a primitive act may change a kind's units."""

ACCESS_WORDS: Final[tuple[AccessWord, ...]] = ("open", "closed")

FactTypeWord = Literal["time", "amount", "yes_no", "text", "bytes", "number", "decimal"]
"""The types of a fact."""

FACT_TYPE_WORDS: Final[tuple[FactTypeWord, ...]] = ("time", "amount", "yes_no", "text", "bytes", "number", "decimal")

ClassWord = Literal["digit", "letter", "space", "punctuation", "line_break", "tab", "symbol", "mark", "unicode_punctuation"]
"""The classes of characters a text admits."""

CLASS_WORDS: Final[tuple[ClassWord, ...]] = ("digit", "letter", "space", "punctuation", "line_break", "tab", "symbol", "mark", "unicode_punctuation")

OperatorWord = Literal["equal", "not_equal", "less_than", "less_than_or_equal", "greater_than", "greater_than_or_equal", "between", "overlaps", "disjoint", "contains", "adjacent", "implies"]
"""The operators of a rule."""

OPERATOR_WORDS: Final[tuple[OperatorWord, ...]] = ("equal", "not_equal", "less_than", "less_than_or_equal", "greater_than", "greater_than_or_equal", "between", "overlaps", "disjoint", "contains", "adjacent", "implies")

RuleValueTypeWord = Literal["time", "amount", "yes_no", "text", "number", "decimal"]
"""The types of a value a rule states."""

RULE_VALUE_TYPE_WORDS: Final[tuple[RuleValueTypeWord, ...]] = ("time", "amount", "yes_no", "text", "number", "decimal")

EffectWord = Literal["value", "fact", "membership"]
"""What a transaction kind's transactions may do."""

EFFECT_WORDS: Final[tuple[EffectWord, ...]] = ("value", "fact", "membership")

GrantWord = Literal["start", "state", "retract", "join", "leave"]
"""The grants an operation kind may need."""

GRANT_WORDS: Final[tuple[GrantWord, ...]] = ("start", "state", "retract", "join", "leave")

PairsWord = Literal["any", "once"]
"""Whether two members may share more than one node."""

PAIRS_WORDS: Final[tuple[PairsWord, ...]] = ("any", "once")

DuplicatesWord = Literal["allowed", "refused"]
"""Whether two nodes may hold the same members."""

DUPLICATES_WORDS: Final[tuple[DuplicatesWord, ...]] = ("allowed", "refused")

OriginWord = Literal["signed", "scheduled", "reacting"]
"""Where a trigger comes from."""

ORIGIN_WORDS: Final[tuple[OriginWord, ...]] = ("signed", "scheduled", "reacting")

FACT_TYPE_NUMBER: Final[dict[FactTypeWord, int]] = {
    "time": 1,
    "amount": 2,
    "yes_no": 3,
    "text": 4,
    "bytes": 5,
    "number": 6,
    "decimal": 7,
}
"""The number each fact type has."""

ACCESS_NUMBER: Final[dict[AccessWord, int]] = {
    "open": 1,
    "closed": 2,
}
"""The number each access has."""

OPERATOR_NUMBER: Final[dict[OperatorWord, int]] = {
    "equal": 1,
    "not_equal": 2,
    "less_than": 3,
    "less_than_or_equal": 4,
    "greater_than": 5,
    "greater_than_or_equal": 6,
    "between": 7,
    "overlaps": 8,
    "disjoint": 9,
    "contains": 10,
    "adjacent": 11,
    "implies": 13,
}
"""The number each operator has."""

EFFECT_NUMBER: Final[dict[EffectWord, int]] = {
    "value": 1,
    "fact": 2,
    "membership": 3,
}
"""The number each effect has."""

LimitPart = Literal["choices", "earliest", "format", "high", "latest", "least", "longest", "low", "most", "scale", "shortest"]
"""The names of the parts the limits of a fact take, over every fact type."""


class KindClass(IntEnum):
    """The class of a kind, each by its number."""

    ENTITY = 1
    AGENT = 5
    MEMBERSHIP = 2
    OPERATION = 3
    TRANSACTION = 4
    TRIGGER = 6


class TextClass(IntEnum):
    """A class of characters a text format admits, each by its bit."""

    DIGIT = 1
    LETTER = 2
    SPACE = 4
    PUNCTUATION = 8
    LINE_BREAK = 16
    TAB = 32
    SYMBOL = 64
    MARK = 128
    UNICODE_PUNCTUATION = 256


CLASS_OF_WORD: Final[dict[ClassWord, TextClass]] = {
    "digit": TextClass.DIGIT,
    "letter": TextClass.LETTER,
    "space": TextClass.SPACE,
    "punctuation": TextClass.PUNCTUATION,
    "line_break": TextClass.LINE_BREAK,
    "tab": TextClass.TAB,
    "symbol": TextClass.SYMBOL,
    "mark": TextClass.MARK,
    "unicode_punctuation": TextClass.UNICODE_PUNCTUATION,
}
"""The class each word names."""
