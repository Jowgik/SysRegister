//! The custom key of a trigger the writer starts.

use crate::command::initiated::Initiated;
use trigger::claim::Custom;
use trigger::source::By;

impl Initiated {
    /// The custom key of the trigger: the kind, its version and by what, so one cause is one ask and the same cause again is a
    /// recorded refusal (founder-rulings.md#transaction, 2026-11-11, answer 4). A cause that aims at a node names the node in its
    /// key (ADR 0004), so two causes of one kind and version at one due time, aimed at two nodes, are two keys. The one place a
    /// writer-started trigger's key is made; the claim holds it to the key's check (`Claim::started`).
    pub(super) fn custom(&self) -> Custom {
        Custom::Key(Self::key(self.caused.kind(), self.caused.version(), &self.caused.by()))
    }

    /// The text of the custom key a cause of the kind `kind` at `version`, by `by`, makes: the kind, "/", the version, "/", then the
    /// cause. The one statement of the key's layout: the key a trigger is made with (`custom`) and the longest a kind's name allows
    /// (`crate::timed::KindStatement`) both read it.
    pub(crate) fn key(kind: &str, version: i64, by: &By) -> String {
        let by = match by {
            By::Time(due) => due.to_string(),
            By::TimeOn { due, node } => format!("{due}/{node}"),
            By::Act(act) => act.to_string(),
            By::ActOn { act, unit } => format!("{act}/{unit}"),
        };
        format!("{kind}/{version}/{by}")
    }
}

#[cfg(test)]
mod tests {
    use super::Initiated;
    use action::operation::{Called, Operation};
    use base::id::{self, Uuid};
    use trigger::claim::{Custom, CUSTOM_LONGEST};
    use trigger::source::{By, Caused};

    fn started(kind: &str, version: i64, by: By) -> Result<Initiated, String> {
        let caused = Caused::new(kind, version, by).map_err(|refusal| format!("a cause refused: {refusal:?}"))?;
        Ok(Initiated::restored(id::issue(), id::issue(), id::issue(), caused))
    }

    fn on(node: Uuid, due: i64) -> By {
        By::TimeOn { due, node }
    }

    #[test]
    fn correct_the_key_of_a_cause_names_its_node_so_two_nodes_at_one_time_differ_and_one_node_twice_is_one_key() -> Result<(), String> {
        let (one, other) = (id::issue(), id::issue());
        let (a, again, b) = (started("expire", 1, on(one, 500))?.custom(), started("expire", 1, on(one, 500))?.custom(), started("expire", 1, on(other, 500))?.custom());
        let later = started("expire", 1, on(one, 501))?.custom();
        let newer = started("expire", 2, on(one, 500))?.custom();
        if a != again || a == b || a == later || a == newer || a != Custom::Key(format!("expire/1/500/{one}")) {
            return Err(format!("keys: {a:?}, {again:?}, {b:?}, {later:?}, {newer:?}"));
        }
        Ok(())
    }

    #[test]
    fn correct_a_scheduled_cause_still_keys_by_its_time_and_a_reacting_one_by_its_act() -> Result<(), String> {
        let act = id::issue();
        let (time, reacting) = (started("tick", 3, By::Time(900))?.custom(), started("follow", 1, By::Act(act))?.custom());
        if time == Custom::Key("tick/3/900".to_owned()) && reacting == Custom::Key(format!("follow/1/{act}")) { Ok(()) } else { Err(format!("keys: {time:?}, {reacting:?}")) }
    }

    #[test]
    fn correct_the_longest_key_a_cause_makes_is_within_the_custom_key_limit_and_the_claim_takes_it() -> Result<(), String> {
        // The longest name a trigger kind may have: the custom key's limit less the rest of the longest key a cause makes, as
        // `timed::KindStatement` holds a name to it.
        let rest = Initiated::key("", i64::MAX, &By::ActOn { act: Uuid::nil(), unit: Uuid::nil() }).len();
        let name = "k".repeat(usize::from(CUSTOM_LONGEST).checked_sub(rest).ok_or("the key's layout alone is past the limit")?);
        let node = id::issue();
        let initiated = started(&name, i64::MAX, on(node, i64::MAX))?;
        let key = initiated.custom();
        let longest = format!("{name}/{}/{}/{node}", i64::MAX, i64::MAX);
        if key != Custom::Key(longest.clone()) || longest.len() > usize::from(CUSTOM_LONGEST) {
            return Err(format!("the longest key is {} bytes, {key:?}; want {longest} within {CUSTOM_LONGEST}", longest.len()));
        }
        initiated
            .proven([0_u8; 32], Called::One(Operation::State), 1, crate::declaration::fact::CheckedFacts::None)
            .map(|_proven| ())
            .map_err(|refusal| format!("the claim refused the longest key: {refusal:?}"))
    }
}
