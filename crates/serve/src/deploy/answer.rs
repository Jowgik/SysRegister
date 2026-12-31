//! What the deploy route answers.

use super::ends::Ends;
use super::step::StepAnswer;
use crate::act_answer::SuggestionAnswer;
use crate::kinds::KindEndAnswer;
use crate::ops::SaidWords;
use base::id::Uuid;
use contract::wire::Kind;
use contract::wire_types;
use engine::cause::Cause;
use engine::outcome::Named;
use engine::refusal_history::RefusalHistory;

/// What an answer of a refusal says when its record holds no unit.
const UNRECORDED: &str = "units break the version moved to, and the refusal's record does not hold which: move again to have them named";

wire_types! {
    /// An act the deploy applied.
    AppliedAnswer {
        wall: String => Kind::Id,
        transaction: String => Kind::Id,
        first: bool => Kind::Flag("true when this is the first answer to the act's ask, false when the outcome replayed"),
    }

    /// The act the engine refused and why: its code with the words of the unit that owns it, the transaction that records the refusal (the
    /// first one's when the refusal repeats it) and, for a move, every unit and node that breaks the version and what to change of each,
    /// or that its record holds none of them.
    RefusedAnswer {
        wall: String => Kind::Id,
        code: String => Kind::Text("the refusal's code"),
        says: Option<String> => Kind::OptionalText("what the refusal says; null for a code whose unit writes no words"),
        next: Option<String> => Kind::OptionalText("the refusal's next step; null for a code whose unit writes no words"),
        transaction: String => Kind::Id,
        units: Vec<String> => Kind::IdList("a unit or node of the wall that breaks the version moved to, in the order of their ids"),
        suggestions: Vec<SuggestionAnswer> => Kind::List(SuggestionAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        unrecorded: Option<UnrecordedAnswer> => Kind::Optional(UnrecordedAnswer::schema),
        first: bool => Kind::Flag("true when this is the first answer to the act's ask, false for a repeated refusal"),
        #[serde(skip_serializing_if = "Option::is_none")]
        count: Option<i64> => Kind::OptionalInteger("how many attempts the repeated refusal has had, the first refusal counted; left out for a first refusal"),
        #[serde(skip_serializing_if = "Option::is_none")]
        first_time as "firstTime": Option<i64> => Kind::OptionalInteger("microseconds, the writer's time of the first refusal of the history; left out for a first refusal"),
        #[serde(skip_serializing_if = "Option::is_none")]
        last_time as "lastTime": Option<i64> => Kind::OptionalInteger("microseconds, the writer's time of the latest attempt of the history; left out for a first refusal"),
        #[serde(skip_serializing_if = "Option::is_none")]
        actor: Option<String> => Kind::OptionalId("the agent that made the repeated refusal's attempts; left out for a first refusal"),
    }

    /// What a refusal of a move says in place of its units when its record holds none (`engine::outcome::Named::Unrecorded`).
    UnrecordedAnswer {
        says: String => Kind::Text("that units break the version moved to, that the refusal's record does not hold which, and how to have them named"),
    }

    /// The kinds of the wall the file leaves out, and those an act gave an end.
    KindEndsAnswer {
        left_out: Vec<String> => Kind::TextList("a kind in force on the wall that the file does not hold: a deploy whose caller signs the step deprecates it"),
        ending: Vec<KindEndAnswer> => Kind::List(KindEndAnswer::schema),
    }

    /// `POST /v1/walls/{wall}/deploy`: what the call applied, what it was refused, and what is left.
    DeployAnswer {
        project: String => Kind::Id,
        wall: String => Kind::Id,
        environment: String => Kind::Text("the environment moved: sandbox or production"),
        applied: Vec<AppliedAnswer> => Kind::List(AppliedAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        refused: Option<RefusedAnswer> => Kind::Optional(RefusedAnswer::schema),
        sealing: Vec<String> => Kind::TextList("a kind whose declaring act is not yet signed: ask again shortly"),
        next: Vec<StepAnswer> => Kind::List(StepAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        kind_ends: Option<KindEndsAnswer> => Kind::Optional(KindEndsAnswer::schema),
        done: bool => Kind::Flag("true when the wall holds the file's version of every kind and nothing is left to sign"),
    }
}

impl DeployAnswer {
    /// The acts this call applied, in order.
    #[must_use]
    pub fn applied(&self) -> &[AppliedAnswer] {
        &self.applied
    }

    /// The act the engine refused, when it refused one.
    #[must_use]
    pub const fn refused(&self) -> Option<&RefusedAnswer> {
        self.refused.as_ref()
    }

    /// The kinds whose declaring act the sealer has not signed yet.
    #[must_use]
    pub fn sealing(&self) -> &[String] {
        &self.sealing
    }

    /// The acts left to sign.
    #[must_use]
    pub fn next(&self) -> &[StepAnswer] {
        &self.next
    }

    /// Whether the wall holds the file's version of every kind.
    #[must_use]
    pub const fn done(&self) -> bool {
        self.done
    }

    /// The kinds of the wall the file leaves out and those an act gave an end, none when the wall has neither.
    #[must_use]
    pub const fn kind_ends(&self) -> Option<&KindEndsAnswer> {
        self.kind_ends.as_ref()
    }
}

impl KindEndsAnswer {
    /// What `ends` holds, none when it holds no kind.
    pub(super) fn of(ends: Ends) -> Option<Self> {
        if ends.left_out.is_empty() && ends.ending.is_empty() { None } else { Some(Self { left_out: ends.left_out, ending: ends.ending }) }
    }
}

impl RefusedAnswer {
    /// The refusal of an act of `wall` by `cause`, which `transaction` records, with what it names as `named` has it: the units and nodes
    /// that break the version and the engine's suggestion for each, or that its record holds none of them.
    pub(super) fn of(wall: Uuid, cause: &Cause, transaction: Uuid, named: &Named, first: bool, history: Option<&RefusalHistory>) -> Self {
        let SaidWords { says, next } = SaidWords::of(&cause.words());
        let (units, suggestions, unrecorded) = match named {
            Named::Units(named) => (named.iter().map(|suggestion| suggestion.unit().to_string()).collect(), SuggestionAnswer::each(named), None),
            Named::Nothing => (Vec::new(), Vec::new(), None),
            Named::Unrecorded => (Vec::new(), Vec::new(), Some(UnrecordedAnswer { says: String::from(UNRECORDED) })),
        };
        let (count, first_time, last_time, actor) = match history {
            Some(history) => (Some(history.count()), Some(history.first_time()), Some(history.last_time()), Some(history.actor().to_string())),
            None => (None, None, None, None),
        };
        Self { wall: wall.to_string(), code: String::from(cause.code()), says, next, transaction: transaction.to_string(), units, suggestions, unrecorded, first, count, first_time, last_time, actor }
    }

    /// The engine's code of the refusal.
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// Every unit and node that breaks the version, as ids.
    #[must_use]
    pub fn units(&self) -> &[String] {
        &self.units
    }
}
