//! What an act answers on the wire (ADR 0005 section 5: "Refusals are the engine's codes, unchanged, with HTTP status by class ..., words
//! and next step per code"): one answer for every route whose act the engine decides, made from the engine's outcome in one match.

use crate::came::Came;
use crate::ops::SaidWords;
use base::id::Uuid;
use contract::wire::Kind;
use contract::wire_types;
use engine::cause::Cause;
use engine::kind_rules::suggest::Suggestion;
use engine::outcome::Outcome;
use engine::refusal_history::RefusalHistory;
use serde::Serialize;
use serde_json::Value;

wire_types! {
    /// One unit or node that breaks the version a refused move goes to, with what breaks and what to change.
    SuggestionAnswer {
        unit: String => Kind::Id,
        says: String => Kind::Text("what of the unit or node breaks the version moved to, and the change that brings it to that version; a sensitive value is never in it"),
    }

    /// What came of a signed act: applied, refused, refused again, or not proven.
    ActAnswer {
        outcome: String => Kind::Text("applied, refused, repeated or unproven"),
        #[serde(skip_serializing_if = "Option::is_none")]
        first: Option<bool> => Kind::OptionalFlag("true when this is the first answer to its ask, false for a replay or a repeated outcome (never left out as false); left out for an unproven act, which records no outcome"),
        code: Option<String> => Kind::OptionalText("the refusal's code; null for an applied act"),
        says: Option<String> => Kind::OptionalText("what the refusal says; null for an applied act and for a code whose unit writes no words"),
        next: Option<String> => Kind::OptionalText("the refusal's next step; null for an applied act and for a code whose unit writes no words"),
        #[serde(skip_serializing_if = "Option::is_none")]
        transaction: Option<String> => Kind::OptionalId("the act's transaction, or the first refusal's when the act repeats it; left out for an unproven act, which records none"),
        #[serde(skip_serializing_if = "Option::is_none")]
        time: Option<i64> => Kind::OptionalInteger("microseconds, the time of the act; left out for an unproven act"),
        units: Vec<String> => Kind::IdList("a unit an applied act made a version of, or a unit or node that breaks the version a refused move goes to"),
        started: Vec<String> => Kind::IdList("a unit an applied act started, in the order the command named them"),
        suggestions: Vec<SuggestionAnswer> => Kind::List(SuggestionAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        count: Option<i64> => Kind::OptionalInteger("how many attempts the repeated refusal has had, the first refusal counted; left out for an applied act, a first refusal and an unproven act"),
        #[serde(skip_serializing_if = "Option::is_none")]
        first_time as "firstTime": Option<i64> => Kind::OptionalInteger("microseconds, the writer's time of the first refusal of the history; left out for an applied act, a first refusal and an unproven act"),
        #[serde(skip_serializing_if = "Option::is_none")]
        last_time as "lastTime": Option<i64> => Kind::OptionalInteger("microseconds, the writer's time of the latest attempt of the history; left out for an applied act, a first refusal and an unproven act"),
        #[serde(skip_serializing_if = "Option::is_none")]
        actor: Option<String> => Kind::OptionalId("the agent that made the repeated refusal's attempts; left out for an applied act, a first refusal and an unproven act"),
    }

    /// The first key of a wall just founded.
    FirstKeyAnswer {
        key: String => Kind::Text("the name of the wall's first key"),
    }
}

impl SuggestionAnswer {
    /// Each suggestion as the wire shows it, in the engine's own words (`Suggestion::says`).
    pub(crate) fn each(suggestions: &[Suggestion]) -> Vec<Self> {
        suggestions.iter().map(|suggestion| Self { unit: suggestion.unit().to_string(), says: suggestion.says() }).collect()
    }
}

impl ActAnswer {
    /// The answer of `outcome`. A refusal's words are those of the unit that owns its code (`Cause::words`).
    pub(crate) fn of(outcome: &Outcome) -> Self {
        match outcome {
            // The units the act made a version of, so a developer whose body started a unit (its id is the engine's, ADR 0004) is told it.
            Outcome::Applied(done) => {
                let SaidWords { says, next } = SaidWords::none();
                Self {
                    outcome: String::from(Came::Applied.word()),
                    first: Some(done.is_first()),
                    code: None,
                    says,
                    next,
                    transaction: Some(done.transaction().to_string()),
                    time: Some(done.time()),
                    units: done.versions().iter().map(|version| version.unit().to_string()).collect(),
                    started: done.versions().iter().filter(|version| version.version() == 1).map(|version| version.unit().to_string()).collect(),
                    suggestions: Vec::new(),
                    count: None,
                    first_time: None,
                    last_time: None,
                    actor: None,
                }
            }
            Outcome::Refused(done) => Self::recorded(&Came::Refused, &done.cause(), done.transaction(), done.time(), &done.blockers(), done.suggestions(), done.is_first()),
            Outcome::Repeated(done) => Self::repeated(&Came::Repeated, &done.cause(), done.first(), done.time(), &done.blockers(), done.suggestions(), done.history()),
            Outcome::Unproven(refusal) => {
                let SaidWords { says, next } = SaidWords::of(&refusal.words());
                Self {
                    outcome: String::from(Came::Unproven.word()),
                    first: None,
                    code: Some(String::from(refusal.code())),
                    says,
                    next,
                    transaction: None,
                    time: None,
                    units: Vec::new(),
                    started: Vec::new(),
                    suggestions: Vec::new(),
                    count: None,
                    first_time: None,
                    last_time: None,
                    actor: None,
                }
            }
        }
    }

    /// A refusal the record holds under `transaction`, with the units and nodes it names and its replay marker.
    fn recorded(came: &Came, cause: &Cause, transaction: Uuid, time: i64, blockers: &[Uuid], suggestions: &[Suggestion], first: bool) -> Self {
        let SaidWords { says, next } = SaidWords::of(&cause.words());
        Self {
            outcome: String::from(came.word()),
            first: Some(first),
            code: Some(String::from(cause.code())),
            says,
            next,
            transaction: Some(transaction.to_string()),
            time: Some(time),
            units: blockers.iter().map(Uuid::to_string).collect(),
            started: Vec::new(),
            suggestions: SuggestionAnswer::each(suggestions),
            count: None,
            first_time: None,
            last_time: None,
            actor: None,
        }
    }

    /// A repeated refusal, with the units and nodes it names and its typed attempt history; never the first answer to its ask.
    fn repeated(came: &Came, cause: &Cause, transaction: Uuid, time: i64, blockers: &[Uuid], suggestions: &[Suggestion], history: &RefusalHistory) -> Self {
        let SaidWords { says, next } = SaidWords::of(&cause.words());
        Self {
            outcome: String::from(came.word()),
            first: Some(false),
            code: Some(String::from(cause.code())),
            says,
            next,
            transaction: Some(transaction.to_string()),
            time: Some(time),
            units: blockers.iter().map(Uuid::to_string).collect(),
            started: Vec::new(),
            suggestions: SuggestionAnswer::each(suggestions),
            count: Some(history.count()),
            first_time: Some(history.first_time()),
            last_time: Some(history.last_time()),
            actor: Some(history.actor().to_string()),
        }
    }
}

/// `POST /v1/walls/{wall}/founding`: what came of the founding act, and the wall's first key beside it.
#[derive(Debug, Serialize)]
pub struct FoundingAnswer {
    #[serde(flatten)]
    act: ActAnswer,
    #[serde(flatten)]
    first: FirstKeyAnswer,
}

impl FoundingAnswer {
    /// The answer of a founding that came to `outcome`, its first key named `key`.
    pub(crate) fn of(outcome: &Outcome, key: String) -> Self {
        Self { act: ActAnswer::of(outcome), first: FirstKeyAnswer { key } }
    }

    /// The answer's fields and what each holds, as the contract shows them: an act's, and the first key's.
    #[must_use]
    pub fn schema() -> Value {
        let mut shown = ActAnswer::schema();
        if let (Value::Object(fields), Value::Object(first)) = (&mut shown, FirstKeyAnswer::schema()) {
            fields.extend(first);
        }
        shown
    }
}
