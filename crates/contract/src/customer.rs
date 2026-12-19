//! The answers of the customer console's unit reads: a unit's statement in a measure, its state at a system time and at a business date.

use crate::anchored::{HeadAnswer, ProofAnswer};
use crate::answer::utc_text;
use crate::names::name_of;
use crate::refusal::Refusal;
use crate::wire::{Kind, base64};
use crate::wire_types;
use base::fact::FactValue;
use base::id::Uuid;
use engine::read::{AsOf, Dated, State, StatementLine};
use std::collections::BTreeMap;

wire_types! {
    /// One line of a unit's statement: the act that moved the holding, the amount and the balance after it.
    StatementLineAnswer {
        transaction: String => Kind::Id,
        time: i64 => Kind::Integer("microseconds, the time of the act"),
        line: i64 => Kind::Integer("the line's place in its transaction, from 1"),
        amount: i64 => Kind::Integer("the line's amount in minor units, signed"),
        balance: i64 => Kind::Integer("the holding's balance after the line, in minor units"),
    }

    /// `GET /v1/walls/{wall}/units/{unit}/statement`: the unit's holding lines in one measure over a period, in the order made.
    StatementAnswer {
        unit: String => Kind::Id,
        measure: String => Kind::Id,
        from: String => Kind::Text("ISO 8601 UTC time the period starts, held"),
        to: String => Kind::Text("ISO 8601 UTC time the period ends, held"),
        lines: Vec<StatementLineAnswer> => Kind::List(StatementLineAnswer::schema),
    }

    /// One fact in force in a unit's state.
    StateFactAnswer {
        attribute: String => Kind::Id,
        name: Option<String> => Kind::OptionalText("the fact's name as the declaring act stated it; null when none was stated"),
        value_type as "valueType": i64 => Kind::Integer("the number of the value's type"),
        value: String => Kind::Base64("the value as the unit encodes it; a sensitive value is the sealed bytes its row holds"),
    }

    /// The net of one holding in a unit's state.
    HoldingNetAnswer {
        measure: String => Kind::Id,
        net: i64 => Kind::Integer("the sum of the holding's lines, in minor units"),
    }

    /// `GET /v1/walls/{wall}/units/{unit}/as-of`: the unit as it stood at a system time.
    AsOfAnswer {
        unit: String => Kind::Id,
        at: String => Kind::Text("ISO 8601 UTC time asked"),
        stood: bool => Kind::Flag("true when a version of the unit was made at or before the time"),
        version: Option<i64> => Kind::OptionalNumber("the last version made at or before the time; null when none"),
        transaction: Option<String> => Kind::OptionalText("the transaction that made that version; null when none"),
        facts: Vec<StateFactAnswer> => Kind::List(StateFactAnswer::schema),
        holdings: Vec<HoldingNetAnswer> => Kind::List(HoldingNetAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/units/{unit}/dated`: the unit as it stood at a business date, with the proof of its version.
    DatedAnswer {
        unit: String => Kind::Id,
        date: String => Kind::Text("ISO 8601 UTC time asked"),
        stood: bool => Kind::Flag("true when a version stood dated by then"),
        version: Option<i64> => Kind::OptionalNumber("the version in force at the date; null when none"),
        transaction: Option<String> => Kind::OptionalText("the transaction that made that version; null when none"),
        business_date as "businessDate": Option<i64> => Kind::OptionalNumber("microseconds, the business date the version states; null when none"),
        facts: Vec<StateFactAnswer> => Kind::List(StateFactAnswer::schema),
        holdings: Vec<HoldingNetAnswer> => Kind::List(HoldingNetAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        proof: Option<ProofAnswer> => Kind::Optional(ProofAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        sealing: Option<HeadAnswer> => Kind::Optional(HeadAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        head: Option<HeadAnswer> => Kind::Optional(HeadAnswer::schema),
    }
}

impl StatementAnswer {
    /// The statement of `unit` in `measure` from `from` to `to` (microseconds), its lines `lines`.
    ///
    /// # Errors
    /// `utc_text`'s refusal of a time it cannot write.
    pub fn of(unit: Uuid, measure: Uuid, from: i64, to: i64, lines: &[StatementLine]) -> Result<Self, Refusal> {
        let lines = lines
            .iter()
            .map(|line| StatementLineAnswer { transaction: line.row().tx().to_string(), time: line.time(), line: line.row().line(), amount: line.row().amount(), balance: line.row().balance() })
            .collect();
        Ok(Self { unit: unit.to_string(), measure: measure.to_string(), from: utc_text(from)?, to: utc_text(to)?, lines })
    }
}

/// The facts and holdings of `state`, each fact named by `labels`.
fn state_parts(state: &State, labels: &BTreeMap<Uuid, String>) -> (Vec<StateFactAnswer>, Vec<HoldingNetAnswer>) {
    let facts = state.facts().iter().map(|(attribute, value)| StateFactAnswer::of(*attribute, value, labels)).collect();
    let holdings = state.holdings().iter().map(|(measure, net)| HoldingNetAnswer { measure: measure.to_string(), net: *net }).collect();
    (facts, holdings)
}

impl StateFactAnswer {
    /// The fact of `attribute` holding `value`, named by `labels`.
    fn of(attribute: Uuid, value: &FactValue, labels: &BTreeMap<Uuid, String>) -> Self {
        Self { attribute: attribute.to_string(), name: name_of(labels, attribute).map(String::from), value_type: value.fact_type().number(), value: base64(&value.encode()) }
    }
}

impl AsOfAnswer {
    /// The unit `unit` as `stood` holds it at the system time `at` (microseconds), its facts named by `labels`.
    ///
    /// # Errors
    /// `utc_text`'s refusal of a time it cannot write.
    pub fn of(unit: Uuid, at: i64, stood: &AsOf, labels: &BTreeMap<Uuid, String>) -> Result<Self, Refusal> {
        let at = utc_text(at)?;
        Ok(match stood {
            AsOf::Stood { version, state } => {
                let (facts, holdings) = state_parts(state, labels);
                Self { unit: unit.to_string(), at, stood: true, version: Some(version.version()), transaction: Some(version.tx().to_string()), facts, holdings }
            }
            AsOf::Absent => Self { unit: unit.to_string(), at, stood: false, version: None, transaction: None, facts: Vec::new(), holdings: Vec::new() },
        })
    }
}

impl DatedAnswer {
    /// The unit `unit` as `dated` holds it at the business date `date` (microseconds), its facts named by `labels`.
    ///
    /// # Errors
    /// `utc_text`'s refusal of a time it cannot write; `CountBeyondRange` (the seal's) for a proof's place that does not fit 63 bits.
    pub fn of(unit: Uuid, date: i64, dated: &Dated, labels: &BTreeMap<Uuid, String>) -> Result<Self, Refusal> {
        let date = utc_text(date)?;
        Ok(match dated {
            Dated::Stood(proven) => {
                let (facts, holdings) = state_parts(proven.state(), labels);
                Self {
                    unit: unit.to_string(),
                    date,
                    stood: true,
                    version: Some(proven.version().version()),
                    transaction: Some(proven.version().tx().to_string()),
                    business_date: Some(proven.date()),
                    facts,
                    holdings,
                    proof: Some(ProofAnswer::of(proven.proof())?),
                    sealing: Some(HeadAnswer::of(proven.sealing_head())),
                    head: Some(HeadAnswer::of(proven.head_signed())),
                }
            }
            Dated::Absent => Self {
                unit: unit.to_string(),
                date,
                stood: false,
                version: None,
                transaction: None,
                business_date: None,
                facts: Vec::new(),
                holdings: Vec::new(),
                proof: None,
                sealing: None,
                head: None,
            },
        })
    }
}
