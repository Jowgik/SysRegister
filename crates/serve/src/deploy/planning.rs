//! The planning of what is left to sign.

use super::act::Act;
use super::ends::{Ends, Signs};
use super::moving::Moving;
use super::planned::Planned;
use super::step::StepAnswer;
use super::target_version::TargetVersion;
use crate::{Front, Opened};
use base::id::Uuid;
use contract::definitions::{Compiled, Fault, Refused};
use contract::names::Names;
use contract::refusal::Refusal;
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::kinds::HeldKind;
use engine::kind_rules::updates::UpdateReason;
use std::collections::{BTreeMap, BTreeSet};

impl Front {
    /// What is left to sign so that `wall` holds the file's version of every kind of `compiled`: read from the project's and the wall's own
    /// records (their standing declarations, the kind versions their acts carry and the ends their acts gave the kinds), never from what an
    /// earlier call said. A step of a kind's end is asked only of a caller that `signs` it. Every step is signed for `reason`, the deploy's.
    pub(super) async fn planned(&self, project: &Opened, wall: &Opened, compiled: &Compiled, text: &str, signs: &Signs, reason: &UpdateReason) -> Result<Planned, Refusal> {
        let (project_wall, moved_wall) = (project.writer.wall(), wall.writer.wall());
        let names = Names::of(project_wall);
        let (in_project, in_wall) = (self.standing(project).await?, self.standing(wall).await?);
        let mut fact_of: BTreeMap<Uuid, &str> = BTreeMap::new();
        for kind in compiled.kinds() {
            for fact in kind.facts() {
                let _first = fact_of.insert(names.attribute(fact).map_err(Refusal::from)?, fact.as_str());
            }
        }
        for standing in [&in_project, &in_wall] {
            for declaration in compiled.declarations() {
                if let (Some(held), Some(fact)) = (standing.get(&declaration.attribute()), fact_of.get(&declaration.attribute()))
                    && (held.limits() != declaration.limits() || held.need() != declaration.need())
                {
                    return Err(Refusal::Definitions(Refused::new(Fault::FactLimitsChanged, 1, &format!("facts.{fact}")).lined(text, &[fact])));
                }
            }
        }
        let mut next = Vec::new();
        let new_in_project: Vec<Uuid> = compiled.declarations().iter().map(FactDeclaration::attribute).filter(|attribute| !in_project.contains_key(attribute)).collect();
        if !new_in_project.is_empty() {
            next.push(StepAnswer::declare_facts(project_wall, project_wall, &new_in_project, reason));
        }
        let (carried, in_force_wall) = (self.carriages(project).await?, self.carriages(wall).await?.in_force(moved_wall)?);
        let mut wall_needs: BTreeSet<Uuid> = BTreeSet::new();
        let mut measure_needs: BTreeSet<Uuid> = BTreeSet::new();
        let mut moves = Vec::new();
        let mut sealing = Vec::new();
        // Every operation kind is declared before any trigger whose call pins to it: a trigger's call pins to the version the deploy
        // declares or holds (`compile_with`), so its operation's declaration comes first.
        for kind in compiled.in_deploy_order() {
            let target = TargetVersion::of(&carried, &in_force_wall, kind)?;
            if in_force_wall.in_force(kind.name()).map(HeldKind::version) == Some(target.version()) {
                continue;
            }
            for fact in kind.facts() {
                let _first = wall_needs.insert(names.attribute(fact).map_err(Refusal::from)?);
            }
            measure_needs.extend(kind.measures().iter().copied());
            match target {
                TargetVersion::Next(version) => next.push(StepAnswer::carrying(&Act::DeclareKind, (project_wall, project_wall), (kind.class().number(), version, kind.body()), kind.name(), &[], reason)),
                TargetVersion::Declared(held) => match self.moving(project, held, kind, moved_wall, reason).await? {
                    Moving::Ready(step) => moves.push(*step),
                    Moving::Sealing => sealing.push(String::from(kind.name())),
                },
            }
        }
        let mut missing: Vec<Uuid> = compiled.declarations().iter().map(FactDeclaration::attribute).filter(|attribute| wall_needs.contains(attribute) && !in_wall.contains_key(attribute)).collect();
        let measures_in_wall = self.standing_measures(wall).await?;
        missing.extend(compiled.measures().iter().map(|(measure, _name)| *measure).filter(|measure| measure_needs.contains(measure) && !measures_in_wall.contains(measure)));
        if !missing.is_empty() {
            next.push(StepAnswer::declare_facts(project_wall, moved_wall, &missing, reason));
        }
        // A step of a kind's end is an act of its own, one a kind: a move holds another kind's whole version, and a file that only leaves a
        // kind out has no move to hold the step. A kind the file holds again is put back before the wall moves to its version; a kind the
        // file leaves out is deprecated last, once the wall holds the file's version of every kind, so a deploy refused on the way
        // deprecates nothing.
        let ends = Ends::of(&wall.writer.kinds().await?, compiled, crate::now_micros()?);
        if *signs == Signs::Ends {
            next.extend(ends.back.iter().map(|kind| StepAnswer::ending(&Act::Keep, project_wall, moved_wall, kind, reason)));
        }
        next.extend(moves);
        if *signs == Signs::Ends && next.is_empty() && sealing.is_empty() {
            next.extend(ends.left_out.iter().map(|kind| StepAnswer::ending(&Act::Deprecate, project_wall, moved_wall, kind, reason)));
        }
        Ok(Planned { next, sealing, ends })
    }
}
