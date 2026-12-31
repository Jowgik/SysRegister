//! The definitions file's words in the two SDKs, made from the types that read the file (`definitions`, `operation_def`,
//! `membership_def`, `trigger_def`): the atoms with the numbers of their kinds' classes, the fact types with their numbers, the names of
//! each type's limits, the classes of characters with their bits, and every other closed set a kind writes, with its numbers where the
//! file's type is turned to the engine's. The program `sdk-codes` (`src/bin/sdk_codes.rs`) writes each file, and its `check` refuses a
//! committed file that is not this text (`scripts/ci/generated.sh sdk-tables`). No SDK file writes one of these words' lists by hand.

pub mod taken;

use crate::definitions::limits_file::{ClassWord, LimitsFile};
use crate::definitions::rule_def::{OperatorWord, ValueFile};
use crate::definitions::transaction_def::EffectWord;
use crate::definitions::{AccessWord, AtomWord};
use crate::membership_def::{DuplicatesWord, PairsWord};
use crate::operation_def::{GrantWord, TypeWord};
use crate::trigger_def::OriginFile;
use serde::de::DeserializeOwned;
use std::collections::BTreeSet;
use std::fmt::Debug;
use std::io::Error;
use unit::operations::ParameterType;

/// The TypeScript SDK's words, from the repository's root.
pub const TYPESCRIPT: &str = "sdk/typescript/src/definition_words.ts";

/// The Python SDK's words, from the repository's root.
pub const PYTHON: &str = "sdk/python/src/sysregister/_definition_words.py";

/// The key an object of the file names its case by.
const TAG: &str = "type";

/// One closed set of words: the name of its list, the name of its type, what it is, and the words.
#[derive(Debug)]
pub struct Set {
    list: &'static str,
    name: &'static str,
    says: &'static str,
    words: &'static [&'static str],
}

/// The number of each word of a set: the name of the table, the name of the set's type, what it is, and each word with its number.
#[derive(Debug)]
pub struct Numbers {
    table: &'static str,
    name: &'static str,
    says: &'static str,
    rows: Vec<(&'static str, i64)>,
}

/// A set both SDKs publish as an enum: its name, what it is, and its cases.
#[derive(Debug)]
pub struct Published {
    name: &'static str,
    says: &'static str,
    cases: Vec<Case>,
}

/// One case of a published enum: its word, its name in Rust and its number.
#[derive(Debug)]
pub struct Case {
    word: &'static str,
    name: String,
    number: i64,
}

/// Every closed set of the file, each read from its own type.
fn sets() -> Result<Vec<Set>, Error> {
    Ok(vec![
        Set { list: "ATOM_WORDS", name: "AtomWord", says: "The atoms a kind is of.", words: taken::words::<AtomWord>()? },
        Set { list: "ACCESS_WORDS", name: "AccessWord", says: "Whether a primitive act may change a kind's units.", words: taken::words::<AccessWord>()? },
        Set { list: "FACT_TYPE_WORDS", name: "FactTypeWord", says: "The types of a fact.", words: taken::tags::<LimitsFile>(TAG)? },
        Set { list: "CLASS_WORDS", name: "ClassWord", says: "The classes of characters a text admits.", words: taken::words::<ClassWord>()? },
        Set { list: "OPERATOR_WORDS", name: "OperatorWord", says: "The operators of a rule.", words: taken::words::<OperatorWord>()? },
        Set { list: "RULE_VALUE_TYPE_WORDS", name: "RuleValueTypeWord", says: "The types of a value a rule states.", words: taken::tags::<ValueFile>(TAG)? },
        Set { list: "EFFECT_WORDS", name: "EffectWord", says: "What a transaction kind's transactions may do.", words: taken::words::<EffectWord>()? },
        Set { list: "GRANT_WORDS", name: "GrantWord", says: "The grants an operation kind may need.", words: taken::words::<GrantWord>()? },
        Set { list: "PAIRS_WORDS", name: "PairsWord", says: "Whether two members may share more than one node.", words: taken::words::<PairsWord>()? },
        Set { list: "DUPLICATES_WORDS", name: "DuplicatesWord", says: "Whether two nodes may hold the same members.", words: taken::words::<DuplicatesWord>()? },
        Set { list: "ORIGIN_WORDS", name: "OriginWord", says: "Where a trigger comes from.", words: taken::tags::<OriginFile>(TAG)? },
    ])
}

/// Every set whose words the engine numbers, each number read from the engine's own type.
fn tables() -> Result<Vec<Numbers>, Error> {
    Ok(vec![
        Numbers { table: "FACT_TYPE_NUMBER", name: "FactTypeWord", says: "The number each fact type has.", rows: fact_types()? },
        Numbers { table: "ACCESS_NUMBER", name: "AccessWord", says: "The number each access has.", rows: numbered(|word: &AccessWord| word.access().number())? },
        Numbers { table: "OPERATOR_NUMBER", name: "OperatorWord", says: "The number each operator has.", rows: numbered(|word: &OperatorWord| word.operator().number())? },
        Numbers { table: "EFFECT_NUMBER", name: "EffectWord", says: "The number each effect has.", rows: numbered(|word: &EffectWord| word.effect().number())? },
    ])
}

/// Every set the SDKs publish as an enum.
fn published() -> Result<Vec<Published>, Error> {
    Ok(vec![
        Published { name: "KindClass", says: "The class of a kind, each by its number.", cases: cases(|word: &AtomWord| word.class().number())? },
        Published { name: "TextClass", says: "A class of characters a text format admits, each by its bit.", cases: classes()? },
    ])
}

/// Each class of characters with the bit the declaration unit gives it.
fn classes() -> Result<Vec<Case>, Error> {
    cases(|word: &ClassWord| word.class().bit())
}

/// Each fact type's word with its number, the number `base::fact::FactType` gives it.
fn fact_types() -> Result<Vec<(&'static str, i64)>, Error> {
    taken::tags::<LimitsFile>(TAG)?
        .iter()
        .map(|word| match taken::read::<TypeWord>(word)?.parameter() {
            ParameterType::Fact(fact_type) => Ok((*word, fact_type.number())),
            ParameterType::Unit(kind) => Err(Error::other(format!("the limits' type {word} is read as the unit kind {kind}"))),
        })
        .collect()
}

/// Each word of `T` with the number `number` reads from it.
fn numbered<T: DeserializeOwned>(number: impl Fn(&T) -> i64) -> Result<Vec<(&'static str, i64)>, Error> {
    taken::words::<T>()?.iter().map(|word| Ok((*word, number(&taken::read::<T>(word)?)))).collect()
}

/// Each word of `T` with the name of its case and the number `number` reads from it.
fn cases<T: DeserializeOwned + Debug>(number: impl Fn(&T) -> i64) -> Result<Vec<Case>, Error> {
    taken::words::<T>()?
        .iter()
        .map(|word| {
            let read = taken::read::<T>(word)?;
            Ok(Case { word, name: format!("{read:?}"), number: number(&read) })
        })
        .collect()
}

/// The words as strings of either language, `between` standing between two.
fn quoted(words: impl IntoIterator<Item = &'static str>, between: &str) -> String {
    words.into_iter().map(|word| format!("\"{word}\"")).collect::<Vec<_>>().join(between)
}

/// One text for each of `items`, one after another.
pub(crate) fn lines<T>(items: &[T], line: impl Fn(&T) -> String) -> String {
    items.iter().map(line).collect::<Vec<_>>().concat()
}

/// The text of the TypeScript file.
///
/// # Errors
/// A type of the file that names no list of its words.
pub fn typescript() -> Result<String, Error> {
    let sets = lines(&sets()?, |set| {
        let Set { list, name, says, words } = set;
        format!("\n/** {says} */\nexport const {list} = [{}] as const;\n\nexport type {name} = (typeof {list})[number];\n", quoted(words.iter().copied(), ", "))
    });
    let tables = lines(&tables()?, |held| {
        let Numbers { table, name, says, rows } = held;
        let numbers = lines(rows, |(word, number)| format!("  {word}: {number}n,\n"));
        format!("\n/** {says} */\nexport const {table}: {{ readonly [word in {name}]: bigint }} = {{\n{numbers}}};\n")
    });
    let parts = taken::tags::<LimitsFile>(TAG)?
        .iter()
        .map(|word| Ok(format!("  readonly {word}: {};\n", quoted(taken::parts::<LimitsFile>(TAG, word)?.iter().copied(), " | "))))
        .collect::<Result<Vec<_>, Error>>()?
        .concat();
    let published = lines(&published()?, |held| {
        let Published { name, says, cases } = held;
        let cases = lines(cases, |case| format!("  {} = {},\n", case.name, case.number));
        format!("\n/** {says} */\nexport enum {name} {{\n{cases}}}\n")
    });
    let by_word = lines(&classes()?, |case| format!("  {}: TextClass.{},\n", case.word, case.name));
    Ok(format!(
        "// Made by crates/contract/src/sdk_words.rs from the types that read the definitions file: never edited by hand.\n\
         // Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.\n\
         {sets}{tables}\n\
         /** The names of the parts each fact type's limits take. */\n\
         export interface LimitParts {{\n{parts}}}\n\
         {published}\n\
         /** The class each word names. */\n\
         export const CLASS_OF_WORD: {{ readonly [word in ClassWord]: TextClass }} = {{\n{by_word}}};\n"
    ))
}

/// The text of the Python file.
///
/// # Errors
/// A type of the file that names no list of its words.
pub fn python() -> Result<String, Error> {
    let sets = lines(&sets()?, |set| {
        let Set { list, name, says, words } = set;
        let written = quoted(words.iter().copied(), ", ");
        format!("\n{name} = Literal[{written}]\n\"\"\"{says}\"\"\"\n\n{list}: Final[tuple[{name}, ...]] = ({written})\n")
    });
    let tables = lines(&tables()?, |held| {
        let Numbers { table, name, says, rows } = held;
        let numbers = lines(rows, |(word, number)| format!("    \"{word}\": {number},\n"));
        format!("\n{table}: Final[dict[{name}, int]] = {{\n{numbers}}}\n\"\"\"{says}\"\"\"\n")
    });
    let parts = taken::tags::<LimitsFile>(TAG)?
        .iter()
        .map(|word| taken::parts::<LimitsFile>(TAG, word))
        .collect::<Result<Vec<_>, Error>>()?;
    let parts: BTreeSet<&'static str> = parts.into_iter().flatten().copied().collect();
    let parts = quoted(parts, ", ");
    let published = lines(&published()?, |held| {
        let Published { name, says, cases } = held;
        let cases = lines(cases, |case| format!("    {} = {}\n", case.word.to_uppercase(), case.number));
        format!("\n\nclass {name}(IntEnum):\n    \"\"\"{says}\"\"\"\n\n{cases}")
    });
    let by_word = lines(&classes()?, |case| format!("    \"{}\": TextClass.{},\n", case.word, case.word.to_uppercase()));
    Ok(format!(
        "\"\"\"Made by crates/contract/src/sdk_words.rs from the types that read the definitions file: never edited by hand.\n\
         \n\
         Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.\n\
         \"\"\"\n\
         \n\
         from __future__ import annotations\n\
         \n\
         from enum import IntEnum\n\
         from typing import Final, Literal\n\
         {sets}{tables}\n\
         LimitPart = Literal[{parts}]\n\
         \"\"\"The names of the parts the limits of a fact take, over every fact type.\"\"\"\n\
         {published}\n\
         \n\
         CLASS_OF_WORD: Final[dict[ClassWord, TextClass]] = {{\n{by_word}}}\n\
         \"\"\"The class each word names.\"\"\"\n"
    ))
}
