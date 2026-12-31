//! Makes the body of a transaction kind.

use crate::definitions::Fault;
use crate::definitions::kind_file::KindFile;
use crate::definitions::transaction_def::EffectWord;
use crate::names::Names;
use unit::shelf::{Body, Class as KindClass};
use unit::transactions::{Effect, Transaction};

/// The body of a transaction kind and its class: its effects, and the facts its transactions may state but the state, each marked as the
/// file marks it, made by the transaction unit's own door.
///
/// # Errors
/// The attribute naming's fault; the kind unit's refusal (`EffectsNone`, `AttributeRepeated`), passed whole.
pub(crate) fn transaction(kind: &KindFile, names: &Names) -> Result<(KindClass, Vec<u8>), Fault> {
    let effects: Vec<Effect> = kind.effects.iter().flatten().map(EffectWord::effect).collect();
    let mut attributes = Vec::with_capacity(kind.facts.len());
    for fact in kind.facts.iter().filter(|fact| fact.name != kind.state) {
        attributes.push((names.attribute(&fact.name).map_err(|refused| refused.fault())?, fact.mark()));
    }
    let body = Transaction::allowing(&effects, &attributes).map_err(Fault::Kind)?;
    body.satisfiable().map_err(Fault::Kind)?;
    let mut bytes = Vec::new();
    body.put(&mut bytes);
    Ok((KindClass::Transaction, bytes))
}
