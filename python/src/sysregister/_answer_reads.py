"""How one field of an answer is read, each way once: the decoders of `answers`, made from docs/contract.json, call these and `Fields` alone.

A field that is absent, of another type or malformed is a `WireError` naming it.
"""

from __future__ import annotations

from typing import TypeVar

from .errors import WireError, checked_code
from .fact import FactValue, Stance, ValueMalformed, decode_value, stance_of
from .fields import Fields
from .ids import Id, IdMalformed, parse_id
from .octets import Base64Malformed, from_base64
from .secretkey import SecretKey, SecretKeyUnreadable, ShownOnce

W = TypeVar("W", bound=str)


def _id_in(where: str, name: str, text: str) -> Id:
    try:
        return parse_id(text)
    except IdMalformed as failure:
        raise WireError(where, f"field {name} is not an id: {failure}") from failure


def _bytes_in(where: str, name: str, text: str) -> bytes:
    try:
        return from_base64(text)
    except Base64Malformed as failure:
        raise WireError(where, f"field {name} is not base64: {failure}") from failure


def id_of(fields: Fields, name: str) -> Id:
    """The id the field `name` holds."""
    return _id_in(fields.where, name, fields.text(name))


def ids_of(fields: Fields, name: str) -> tuple[Id, ...]:
    """The ids the list `name` holds."""
    return tuple(_id_in(fields.where, name, each) for each in fields.texts(name))


def bytes_of(fields: Fields, name: str) -> bytes:
    """The bytes the field `name` holds as base64, of any length."""
    return _bytes_in(fields.where, name, fields.text(name))


def sized_of(fields: Fields, name: str, length: int) -> bytes:
    """Bytes of exactly `length` that the field `name` holds as base64."""
    content = bytes_of(fields, name)
    if len(content) != length:
        raise WireError(fields.where, f"field {name} is {len(content)} bytes, not {length}")
    return content


def siblings_of(fields: Fields, name: str, length: int) -> tuple[bytes, ...]:
    """The byte strings, each of exactly `length`, that the list `name` holds as base64: the sibling hashes of a proof's path."""
    siblings: list[bytes] = []
    for each in fields.texts(name):
        content = _bytes_in(fields.where, name, each)
        if len(content) != length:
            raise WireError(fields.where, f"a sibling of {name} is {len(content)} bytes, not {length}")
        siblings.append(content)
    return tuple(siblings)


def _none_of(words: tuple[str, ...]) -> str:
    match words:
        case (only,):
            return f"is not {only}"
        case (one, other):
            return f"is neither {one} nor {other}"
    return f"is none of {', '.join(words[:-1])} or {words[-1]}"


def word_of(fields: Fields, name: str, words: tuple[W, ...]) -> W:
    """The field `name` when it is one of `words`."""
    text = fields.text(name)
    for each in words:
        if each == text:
            return each
    raise WireError(fields.where, f"{name} {text!r} {_none_of(words)}")


def code_of(fields: Fields, name: str) -> str:
    """The refusal's code the field `name` holds: `JG` and digits."""
    return checked_code(fields.text(name), fields.where)


def secret_of(fields: Fields, name: str) -> SecretKey:
    """The secret key the field `name` holds; the error names the part that is wrong and never the text."""
    try:
        return SecretKey.parse(fields.text(name))
    except SecretKeyUnreadable as failure:
        raise WireError(fields.where, f"field {name}: {failure}") from failure


def shown_once_of(fields: Fields, name: str) -> ShownOnce:
    """The key's text the field `name` holds, to be taken once by the caller who saves it."""
    return ShownOnce(fields.text(name))


def cursor_of(fields: Fields, name: str) -> str | None:
    """The cursor of the next page, or None on the last page, which the front answers as empty text."""
    cursor = fields.text(name)
    return None if cursor == "" else cursor


def fact_of(fields: Fields, type_name: str, name: str) -> FactValue:
    """The fact's value the field `name` holds as the unit encodes it, of the type whose number the field `type_name` holds."""
    try:
        return decode_value(fields.number(type_name), bytes_of(fields, name))
    except ValueMalformed as failure:
        raise WireError(fields.where, f"field {name}: {failure}") from failure


def stance_in(fields: Fields, name: str) -> Stance:
    """The stance whose number the field `name` holds."""
    try:
        return stance_of(fields.number(name))
    except ValueMalformed as failure:
        raise WireError(fields.where, f"field {name}: {failure}") from failure
