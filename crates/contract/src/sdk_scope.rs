//! The scope of a grant in the two SDKs, made from the engine's one layout of a clause (`engine::grant::Clause::parts`, with the number
//! `ClauseCase` gives each case): the clauses a developer states and the writer of their bytes. The program `sdk-codes`
//! (`src/bin/sdk_codes.rs`) writes each file, and its `check` refuses a committed file that is not this text (`scripts/ci/generated.sh
//! sdk-tables`). A clause added to the engine, or a part added to a clause, does not build here until it is given its name and its
//! writer, and no SDK file lays out a clause's bytes by hand.
//!
//! A rule inside a clause is written by the SDK's one writer of a rule (`rules.ts`, `rules.py`), the same that writes a kind's rules.

use crate::sdk_words::lines;
use crate::whole::clause_word;
use base::id::Uuid;
use engine::grant::{Clause, ClauseCase, ClausePart};
use operators::rule::{Operand, Operator, Rule};
use std::collections::BTreeSet;
use std::io::Error;

/// The TypeScript SDK's scope, from the repository's root.
pub const TYPESCRIPT: &str = "sdk/typescript/src/scope.ts";

/// The Python SDK's scope, from the repository's root.
pub const PYTHON: &str = "sdk/python/src/sysregister/scope.py";

/// How an SDK writes one part of a clause: the field that holds it, the field's type and the statement that writes its bytes.
#[derive(Debug)]
pub struct Written {
    field: &'static str,
    typed: &'static str,
    put: &'static str,
}

/// One clause of each case, in the order of their numbers: the numbers walked from 1 until one names no case, as
/// `engine::grant::operations` walks the operations, so no list of the cases is kept here.
fn every() -> Result<Vec<Clause>, Error> {
    (1_i64..).map(ClauseCase::from_number).take_while(Result::is_ok).flatten().map(|case| shaped(&case)).collect()
}

/// A clause of the case `case`, read for its number and the order of its parts alone: no value it holds is written to a file.
fn shaped(case: &ClauseCase) -> Result<Clause, Error> {
    Ok(match case {
        ClauseCase::Kind => Clause::Kind(String::new()),
        ClauseCase::Fields => Clause::Fields(BTreeSet::new()),
        ClauseCase::Holds => Clause::Holds(Rule::declared(Operand::ActTime, Operator::Equal, Operand::ActTime).map_err(|refused| Error::other(format!("a rule over the time of the act: {refused:?}")))?),
        ClauseCase::Moves => Clause::Moves { measure: Uuid::nil(), at_most: 0 },
    })
}

/// What a clause of the case `case` limits, as both SDKs say it.
const fn says(case: &ClauseCase) -> &'static str {
    match case {
        ClauseCase::Kind => "Every unit the act touches is of the kind named.",
        ClauseCase::Fields => "Every fact the act states is one of these attributes; a read opens these and no other.",
        ClauseCase::Holds => "The rule holds of every unit the act starts or changes, as the act leaves it.",
        ClauseCase::Moves => "The act moves at most this amount of the measure, in minor units, over all its transfers.",
    }
}

/// How TypeScript writes `part`.
const fn in_typescript(part: &ClausePart<'_>) -> Written {
    match part {
        ClausePart::Name(_) => Written { field: "kind", typed: "string", put: "put.text(clause.kind)" },
        ClausePart::Attributes(_) => Written { field: "fields", typed: "readonly Id[]", put: "putIds(put, clause.fields)" },
        ClausePart::Rule(_) => Written { field: "rule", typed: "Rule", put: "putRule(put, clause.rule)" },
        ClausePart::Measure(_) => Written { field: "measure", typed: "Id", put: "put.id(clause.measure)" },
        ClausePart::Most(_) => Written { field: "atMost", typed: "bigint", put: "put.number(clause.atMost)" },
    }
}

/// How Python writes `part`.
const fn in_python(part: &ClausePart<'_>) -> Written {
    match part {
        ClausePart::Name(_) => Written { field: "kind", typed: "str", put: "put.text(clause.kind)" },
        ClausePart::Attributes(_) => Written { field: "fields", typed: "tuple[Id, ...]", put: "_put_ids(put, clause.fields)" },
        ClausePart::Rule(_) => Written { field: "rule", typed: "Rule", put: "put_rule(put, clause.rule)" },
        ClausePart::Measure(_) => Written { field: "measure", typed: "Id", put: "put.id(clause.measure)" },
        ClausePart::Most(_) => Written { field: "at_most", typed: "int", put: "put.number(clause.at_most)" },
    }
}

/// What stands before the clauses in the TypeScript file.
const TYPESCRIPT_HEAD: &str = r#"// Made by crates/contract/src/sdk_scope.rs from the engine's one layout of a clause (`Clause::parts`): never edited by hand.
// Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.

import { Put } from "./bytes.js";
import type { Id } from "./id.js";
import { putRule } from "./rules.js";
import type { Rule } from "./rules.js";

/** One limit of a grant, named by the word the grants route shows it by. An act that goes beyond it is refused. */
export type Clause =
"#;

/// What stands between the clauses and the writer of each in the TypeScript file.
const TYPESCRIPT_WRITER: &str = r#"
/** What a grant's holder may do with it: all its operation does, or only what every clause admits. A limited scope holds at least one clause. */
export type Scope =
  | { readonly case: "open" }
  | { readonly case: "limited"; readonly first: Clause; readonly rest: readonly Clause[] };

/** The scope that limits nothing. */
export const openScope: Scope = { case: "open" };

/** The scope within every clause given: at least one. */
export function within(first: Clause, ...rest: readonly Clause[]): Scope {
  return { case: "limited", first, rest };
}

/** The ids as the engine holds a set of them: each once, in order. */
function putIds(put: Put, ids: readonly Id[]): void {
  const held = [...new Set(ids)].sort();
  put.count(held.length);
  for (const id of held) {
    put.id(id);
  }
}

function putClause(put: Put, clause: Clause): void {
  switch (clause.clause) {
"#;

/// What ends the TypeScript file.
const TYPESCRIPT_END: &str = r#"  }
}

/** The scope's bytes, as a signed command holds them (`Clauses::encode`): the count of its clauses, then each clause's number and parts. */
export function scopeBytes(scope: Scope): Uint8Array {
  const clauses = scope.case === "open" ? [] : [scope.first, ...scope.rest];
  const put = new Put().count(clauses.length);
  for (const clause of clauses) {
    putClause(put, clause);
  }
  return put.done();
}
"#;

/// What stands before the clauses in the Python file.
const PYTHON_HEAD: &str = r#""""Made by crates/contract/src/sdk_scope.rs from the engine's one layout of a clause (`Clause::parts`): never edited by hand.

Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.
"""

from __future__ import annotations

from collections.abc import Iterable
from dataclasses import dataclass
from typing import Final

from .ids import Id
from .put import Put
from .rules import Rule, put_rule
"#;

/// What stands between the clauses and the writer of each in the Python file.
const PYTHON_WRITER: &str = r#"

@dataclass(frozen=True)
class OpenScope:
    """The scope that limits nothing."""


@dataclass(frozen=True)
class LimitedScope:
    """The scope within every clause it holds: at least one."""

    first: Clause
    rest: tuple[Clause, ...]


Scope = OpenScope | LimitedScope
"""What a grant's holder may do with it: all its operation does, or only what every clause admits."""

OPEN: Final = OpenScope()
"""The scope that limits nothing."""


def within(first: Clause, *rest: Clause) -> LimitedScope:
    """The scope within every clause given: at least one."""
    return LimitedScope(first, rest)


def _put_ids(put: Put, ids: Iterable[Id]) -> None:
    """The ids as the engine holds a set of them: each once, in order."""
    held = sorted(set(ids))
    put.count(len(held))
    for each in held:
        put.id(each)


def _put_clause(put: Put, clause: Clause) -> None:
    match clause:
"#;

/// What ends the Python file.
const PYTHON_END: &str = r#"

def scope_bytes(scope: Scope) -> bytes:
    """The scope's bytes, as a signed command holds them (`Clauses::encode`): the count of its clauses, then each clause's number and parts."""
    match scope:
        case OpenScope():
            clauses: tuple[Clause, ...] = ()
        case LimitedScope(first, rest):
            clauses = (first, *rest)
    put = Put().count(len(clauses))
    for clause in clauses:
        _put_clause(put, clause)
    return put.done()
"#;

/// The text of the TypeScript file.
///
/// # Errors
/// The rule a holds clause is shaped with is refused.
pub fn typescript() -> Result<String, Error> {
    let clauses = every()?;
    let stated = clauses
        .iter()
        .map(|clause| {
            let case = clause.case();
            let fields = clause.parts().iter().map(in_typescript).map(|part| format!("readonly {}: {}", part.field, part.typed)).collect::<Vec<_>>().join("; ");
            format!("  /** {} */\n  | {{ readonly clause: \"{}\"; {fields} }}", says(&case), clause_word(&case))
        })
        .collect::<Vec<_>>()
        .join("\n");
    let written = lines(&clauses, |clause| {
        let puts = lines(&clause.parts(), |part| format!("      {};\n", in_typescript(part).put));
        format!("    case \"{}\":\n      put.number({}n);\n{puts}      break;\n", clause_word(&clause.case()), clause.number())
    });
    Ok([TYPESCRIPT_HEAD, &stated, ";\n", TYPESCRIPT_WRITER, &written, TYPESCRIPT_END].concat())
}

/// The text of the Python file.
///
/// # Errors
/// The rule a holds clause is shaped with is refused.
pub fn python() -> Result<String, Error> {
    let clauses = every()?;
    let stated = lines(&clauses, |clause| {
        let case = clause.case();
        let fields = clause.parts().iter().map(in_python).map(|part| format!("    {}: {}\n", part.field, part.typed)).collect::<Vec<_>>().concat();
        format!("\n\n@dataclass(frozen=True)\nclass {case:?}Clause:\n    \"\"\"{}\"\"\"\n\n{fields}", says(&case))
    });
    let union = clauses.iter().map(|clause| format!("{:?}Clause", clause.case())).collect::<Vec<_>>().join(" | ");
    let named = format!("\n\nClause = {union}\n\"\"\"One limit of a grant. An act that goes beyond it is refused.\"\"\"\n");
    let written = lines(&clauses, |clause| {
        let puts = lines(&clause.parts(), |part| format!("            {}\n", in_python(part).put));
        format!("        case {:?}Clause():\n            put.number({})\n{puts}", clause.case(), clause.number())
    });
    Ok([PYTHON_HEAD, &stated, &named, PYTHON_WRITER, &written, PYTHON_END].concat())
}
