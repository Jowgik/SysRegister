//! Every clause the engine holds is shown by the grants route (`serve::grants::GrantAnswer`; docs/defects.md row 139): the rule of a holds
//! clause with its operands and operator, beside the three other clauses, each under the word the SDKs state it by and with nothing of
//! another clause. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id;
use base::mark::Read;
use contract::whole::clause_word;
use engine::grant::{Clause, Clauses, Row};
use operators::rule::{Holder, Operand, Operator, Rule};
use operators::value::Value;
use serde_json::Value as Json;
use serve::grants::GrantAnswer;
use support::failure::{Failure, same};

/// The text of the field `name` of `held`.
fn text<'held>(held: &'held Json, name: &'static str) -> Result<&'held str, Failure> {
    held.get(name).and_then(Json::as_str).ok_or_else(|| Failure::missing(name, held))
}

#[test]
fn correct_each_clause_the_engine_holds_is_shown_under_its_word_with_its_own_limit_alone() -> Result<(), Failure> {
    let (wall, node, studio, measure) = (id::issue(), id::issue(), id::issue(), id::issue());
    let rule = Rule::declared(Operand::Fact { holder: Holder::Unit, attribute: studio, fact_type: FactType::Text }, Operator::Equal, Operand::Constant(Value::fact(FactValue::text("A")?)))?;
    let clauses = [Clause::Kind(String::from("Booking")), Clause::Fields([studio].into()), Clause::Holds(rule), Clause::Moves { measure, at_most: 500 }];
    let scope = clauses.iter().cloned().fold(Clauses::open(), Clauses::within);
    let shown = serde_json::to_value(GrantAnswer::of(&Row::<Read>::stored(wall, node, Operation::State, scope)))?;
    let answered = shown.get("scope").and_then(Json::as_array).ok_or_else(|| Failure::missing("scope", &shown))?;
    same("the clauses shown", &answered.len(), &clauses.len())?;
    same("whether the scope is shown open", &shown.get("open").and_then(Json::as_bool), &Some(false))?;
    for (clause, answer) in clauses.iter().zip(answered) {
        same("the word of the clause", text(answer, "clause")?, clause_word(&clause.case()))?;
        // Which of its limits the answer holds: its kind, its fields, its rule, its measure and its most.
        let held = (
            answer.get("kind").is_some_and(Json::is_string),
            answer.get("fields").and_then(Json::as_array).is_some_and(|fields| !fields.is_empty()),
            answer.get("rule").is_some(),
            answer.get("measure").is_some_and(Json::is_string),
            answer.get("atMost").is_some_and(Json::is_i64),
        );
        let want = match clause {
            Clause::Kind(_) => (true, false, false, false, false),
            Clause::Fields(_) => (false, true, false, false, false),
            Clause::Holds(_) => (false, false, true, false, false),
            Clause::Moves { .. } => (false, false, false, true, true),
        };
        same("the limits the clause's answer holds", &held, &want)?;
        if let Some(shown) = answer.get("rule") {
            same("the operator of the rule", text(shown, "operator")?, "equal")?;
            if !text(shown, "left")?.contains(&studio.to_string()) || !text(shown, "right")?.contains("\"A\"") {
                return Err(Failure::unequal("the operands of the rule", &(studio, "A"), shown));
            }
        }
    }
    Ok(())
}
