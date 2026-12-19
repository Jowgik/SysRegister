//! Declares on an entity's body the value its kind writes.

use crate::definitions::Fault;
use crate::definitions::kind_file::KindFile;
use crate::names::Names;
use unit::records::Entity;

/// The entity `body` declaring the value its kind writes: its sides, and each measure by the id the project's naming gives it. A kind
/// that writes no value declares none, so every move on its units is refused.
///
/// # Errors
/// The measure naming's fault; the kind unit's refusal of a measure named twice, passed whole.
pub(crate) fn valued(mut body: Entity, kind: &KindFile, names: &Names) -> Result<Entity, Fault> {
    if let Some(value) = &kind.value {
        body = body.valued(value.sides());
        for name in &value.measures {
            body = body.measuring(names.measure(name).map_err(|refused| refused.fault())?).map_err(Fault::Kind)?;
        }
    }
    Ok(body)
}
