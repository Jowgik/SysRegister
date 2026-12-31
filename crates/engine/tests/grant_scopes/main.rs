//! One studio's agent held to its studio by the scopes of the grants it is given after founding (docs/handover/2026-12-28-dev-list.md, rule
//! 16: "Read or write Studio B's data with Studio A's access"; docs/design.md 4.5; ADR 0009). Studios are values of one fact, the world's
//! attribute, on units of one kind in one wall. Each refusal has its good case beside it, and each write refused by a clause is one the
//! ownership rule (docs/design/individual-wall.md) lets pass, so the clause alone refuses it. No assert macro (clippy.toml): each check
//! returns `Result<(), Failure>`.

use action::operation::Operation;
use base::fact::{FactType, FactValue};
use base::id::{self, Uuid};
use engine::cause::Cause;
use engine::command::{Changing, Command, FactAsk, NewGrant, Starting};
use engine::grant::Clause;
use engine::grant::refusal::ScopeRefusal;
use engine::writer::Writer;
use fixture::lane::Lane;
use fixture::mounted::one;
use fixture::outcome::{denied, ok, run};
use fixture::shared::not_yours;
use fixture::world::World;
use node::refusal::Refusal as NodeRefusal;
use operators::rule::{Holder, Operand, Operator, Rule as Guard};
use operators::value::Value;
use record::fact::Stance;
use support::failure::Failure;

/// A wall whose units state a studio (the world's attribute) and a note, and studio A's agent, started with a key of its own and no grant.
struct Studios {
    _lane: Lane,
    writer: Writer,
    /// The first agent, which holds every grant open.
    owner: World,
    /// The wall as studio A's agent acts in it.
    agent: World,
    /// The start of studio A's agent.
    started: Starting,
    /// The attribute of a unit's note.
    note: Uuid,
}

impl Studios {
    async fn founded() -> Result<Self, Failure> {
        let note = id::issue();
        let mut owner = World::mounting().describes(vec![(note, World::any_text())]);
        let (lane, writer) = one(&mut owner).await?;
        let started = owner.starting()?;
        ok(writer.apply(owner.starts(&started)?).await, "studio A's agent started")?;
        let agent = owner.as_agent(&writer, started.unit()).await?;
        Ok(Self { _lane: lane, writer, owner, agent, started, note })
    }

    /// The first agent gives studio A's agent the grant of `operation` within every clause of `clauses`.
    async fn gives(&self, operation: Operation, clauses: Vec<Clause>) -> Result<(), Failure> {
        let grant = clauses.into_iter().fold(NewGrant::new(operation, &self.started), NewGrant::within);
        ok(self.writer.apply(self.owner.command("gives a grant within a scope", Vec::new())?.creating_grant(&grant)?).await, "a grant given within a scope")
    }

    /// The clause "the unit's studio is `studio`".
    fn studio_is(&self, studio: &str) -> Result<Clause, Failure> {
        let held = Operand::Fact { holder: Holder::Unit, attribute: self.owner.attribute, fact_type: FactType::Text };
        Ok(Guard::declared(held, Operator::Equal, Operand::Constant(Value::fact(FactValue::text(studio)?))).map(Clause::Holds)?)
    }

    /// The start of a unit of `studio`.
    fn unit_of(&self, studio: &str) -> Result<Starting, Failure> {
        Ok(self.owner.valued_start(World::sides(true, true))?.stating(self.owner.active()?).stating(self.owner.fact(studio)?))
    }

    /// Studio A's agent asks to state `fact` on `unit`.
    fn states(&self, unit: &Starting, fact: FactAsk) -> Result<Command, Failure> {
        Ok(self.agent.command("studio A's agent states a fact", Vec::new())?.changing(Changing::new(unit.unit()).stating(fact)))
    }

    /// The note `text`.
    fn noted(&self, text: &str) -> Result<FactAsk, Failure> {
        Ok(FactAsk::new(self.note, FactValue::text(text)?, Stance::Assert))
    }
}

/// The refusal of a unit whose studio is not the one the clause names: the operator's own, under the clause.
const fn of_another_studio() -> Cause {
    Cause::Scope(ScopeRefusal::HoldsNot(operators::refusal::Refusal::MustBeEqual))
}

#[test]
fn enforced_a_start_scoped_to_studio_a_starts_units_of_a_and_none_of_b() -> Result<(), Failure> {
    run(async {
        let studios = Studios::founded().await?;
        let clause = studios.studio_is("A")?;
        studios.gives(Operation::Start, vec![clause]).await?;
        ok(studios.writer.apply(studios.agent.starts(&studios.unit_of("A")?)?).await, "a unit of studio A started")?;
        denied(studios.writer.apply(studios.agent.starts(&studios.unit_of("B")?)?).await, &of_another_studio(), "a unit of studio B started")?;
        // The scope limits the one it is given to: the first agent, whose grant is open, starts a unit of studio B.
        ok(studios.writer.apply(studios.owner.starts(&studios.unit_of("B")?)?).await, "a unit of studio B started under an open grant")
    })
}

#[test]
fn enforced_a_state_scoped_to_studio_a_changes_units_of_a_and_none_of_b() -> Result<(), Failure> {
    run(async {
        let studios = Studios::founded().await?;
        // Both units are the agent's own, started under an open Start, so the ownership rule refuses neither change.
        studios.gives(Operation::Start, Vec::new()).await?;
        let clause = studios.studio_is("A")?;
        studios.gives(Operation::State, vec![clause]).await?;
        let (a, b) = (studios.unit_of("A")?, studios.unit_of("B")?);
        for unit in [&a, &b] {
            ok(studios.writer.apply(studios.agent.starts(unit)?).await, "a unit of the agent's own")?;
        }
        ok(studios.writer.apply(studios.states(&a, studios.noted("a class is full")?)?).await, "a note on a unit of studio A")?;
        denied(studios.writer.apply(studios.states(&b, studios.noted("a class is full")?)?).await, &of_another_studio(), "a note on a unit of studio B")?;
        denied(studios.writer.apply(studios.states(&a, studios.owner.fact("B")?)?).await, &of_another_studio(), "a unit of studio A handed to studio B")
    })
}

/// A holds clause judges a unit as the act leaves it, so a scope of that clause alone lets its holder restate the studio of a unit of B it
/// owns as A. A fields clause that leaves the studio out closes that: the studio is then stated by no act under the grant.
#[test]
fn enforced_a_fields_clause_beside_the_studios_rule_keeps_a_unit_of_b_from_being_restated_as_a() -> Result<(), Failure> {
    run(async {
        let studios = Studios::founded().await?;
        studios.gives(Operation::Start, Vec::new()).await?;
        let clause = studios.studio_is("A")?;
        studios.gives(Operation::State, vec![clause, Clause::Fields([studios.note].into())]).await?;
        let (a, b) = (studios.unit_of("A")?, studios.unit_of("B")?);
        for unit in [&a, &b] {
            ok(studios.writer.apply(studios.agent.starts(unit)?).await, "a unit of the agent's own")?;
        }
        ok(studios.writer.apply(studios.states(&a, studios.noted("a class is full")?)?).await, "a note on a unit of studio A")?;
        denied(studios.writer.apply(studios.states(&b, studios.owner.fact("A")?)?).await, &Cause::Scope(ScopeRefusal::FieldOutside), "a unit of studio B restated as studio A's")
    })
}

#[test]
fn private_a_read_scoped_to_fields_opens_them_on_the_studios_own_units_and_nothing_of_another() -> Result<(), Failure> {
    run(async {
        let studios = Studios::founded().await?;
        let clause = studios.studio_is("A")?;
        studios.gives(Operation::Start, vec![clause]).await?;
        studios.gives(Operation::Read, vec![Clause::Fields([studios.owner.attribute].into())]).await?;
        let (a, b) = (studios.unit_of("A")?, studios.unit_of("B")?);
        ok(studios.writer.apply(studios.agent.starts(&a)?).await, "studio A's agent starts a unit of A")?;
        ok(studios.writer.apply(studios.owner.starts(&b)?).await, "the first agent starts a unit of B")?;
        let scope = studios.writer.read_scope(studios.started.unit(), vec![a.unit(), b.unit()]).await?;
        let seen = (scope.reads(studios.owner.attribute, a.unit()), scope.reads(studios.note, a.unit()), scope.reads(studios.owner.attribute, b.unit()), scope.reaches(b.unit()));
        if seen != (true, false, false, false) {
            return Err(Failure::unequal("the studio of A's unit, its note, the studio of B's unit, and whether B's unit is listed", &(true, false, false, false), &seen));
        }
        // The state grant is open here, so the ownership rule alone keeps studio B's unit from studio A's agent.
        studios.gives(Operation::State, Vec::new()).await?;
        denied(studios.writer.apply(studios.states(&b, studios.noted("read by A")?)?).await, &not_yours(), "a note on a unit another agent owns")
    })
}

/// A read is scoped by its fields and by what its holder owns, never by a fact's value: a read grant whose clauses name no field opens
/// nothing, so a rule stated on a read grant alone gives no read at all, never a wider one.
#[test]
fn private_a_read_scoped_by_a_rule_alone_opens_nothing() -> Result<(), Failure> {
    run(async {
        let studios = Studios::founded().await?;
        studios.gives(Operation::Start, Vec::new()).await?;
        let a = studios.unit_of("A")?;
        ok(studios.writer.apply(studios.agent.starts(&a)?).await, "studio A's agent starts a unit of A")?;
        let clause = studios.studio_is("A")?;
        studios.gives(Operation::Read, vec![clause]).await?;
        match studios.writer.read_scope(studios.started.unit(), vec![a.unit()]).await {
            Err(engine::refusal::Refusal::Node(NodeRefusal::NotGranted)) => Ok(()),
            other => Err(Failure::unrefused(&NodeRefusal::NotGranted, &other).within("a read under a grant whose clauses name no field")),
        }
    })
}
