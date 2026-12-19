//! The names of the facts of a wall, read from its stored commands (ADR 0005 section 5; founder, 2026-11-27): each declaring act that
//! stated a name beside its declaration (`engine::declaration::name::stated`), whether the act was a made command or a signed JSON
//! body. The names' one derivation stands in `contract::names`; reading them from a wall's rows is the server's, because it reads
//! through the wall's writer. A declaration that stated no name has none, never a guess.

use crate::{Front, Opened};
use base::codec::Take as _;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::refusal::Refusal;
use engine::command::Sent;
use engine::read::Read;
use engine::recorded::row::CommandRow;
use serde_json::Value;
use std::collections::BTreeMap;

impl Front {
    /// The names of the facts of the wall `opened`, read from its stored commands: each declaring act that stated a name beside its
    /// declaration (`engine::declaration::name::stated`). A command signed over a body states its names in that body's fact
    /// declarations when the body carries them, and none when it does not.
    ///
    /// # Errors
    /// The engine's refusal of a row or of a command's bytes.
    pub(crate) async fn labels(&self, opened: &Opened) -> Result<BTreeMap<Uuid, String>, Refusal> {
        let rows: Vec<CommandRow<Marked>> = self.walls(&opened.environment).select(&opened.writer, &Read::<CommandRow<Marked>>::of()?).await?;
        let mut stated = BTreeMap::new();
        for row in &rows {
            match row.sent()? {
                Sent::Made(command) => stated.extend(engine::declaration::name::stated(&command).into_iter().map(|(attribute, name)| (attribute, String::from(name)))),
                Sent::Written(_unparsed) => {
                    let mut take = row.stored();
                    let _case = take.number()?;
                    let _received = <trigger::claim::Received as base::codec::Part>::take(&mut take)?;
                    let body = take.bytes()?;
                    let Ok(parsed) = serde_json::from_slice::<Value>(body) else {
                        continue;
                    };
                    if let Some(declarations) = parsed.get("declarations").and_then(Value::as_array) {
                        for declaration in declarations {
                            if let Some(fact) = declaration.get("fact") {
                                let attribute = fact.get("attribute").and_then(Value::as_str);
                                let name = fact.get("name").and_then(Value::as_str);
                                if let (Some(attribute), Some(name)) = (attribute, name) {
                                    let attribute = base::id::parse(attribute)?;
                                    let _earlier = stated.insert(attribute, String::from(name));
                                }
                            }
                        }
                    }
                }
            }
        }
        Ok(stated)
    }
}
