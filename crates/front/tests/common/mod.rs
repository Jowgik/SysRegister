//! The one founding of a wall that the front's tests over HTTP stand on (design.md 4.7: "A developer's kinds are held once, in the project, a
//! wall of definitions with no business data"; glossary.md, "Founding act": "the project wall founds with `Carried::declared`, every other
//! wall with the project's sealed act"). A project wall is founded with `Carried::declared`; a business wall is founded with
//! `Carried::moved` carrying the project's sealed declaring act of its Agent kind: `Placing::Under` holds the `Project`, so no business
//! wall is drawn without one. Every harness draws its walls' foundings here (`draw`); none holds a founding of its own. Three files beside this
//! one are included by the harnesses that need them: `sealed.rs` (the sealer this test is signs the project's chain and the act is read
//! from the front), `posted.rs` (a founding sent to its own route) and `paired.rs` (a project founded and sealed for one wall under it).
//! Each is included by path from the harness, as the harnesses of one target are.
//!
//! The state attribute is the harness's: the engine tests that found a wall name theirs, and the front's own is `contract::state::STATE`.

use action::operation::Operation;
use base::fact::FactType;
use base::id::{self, Uuid};
use engine::command::{Command, Founding, Starting};
use engine::declaration::fact::FactDeclaration;
use engine::kind_rules::carried::Carried;
use engine::kind_rules::declaring::Declaring;
use contract::place::{KeyIds, Place};
use contract::wire::base64;
use serde_json::{Value, json};
use test_units::wall::widest;
use trigger::key::{KeyNamed, OriginKey};
use unit::access::Access;
use unit::agent::Agent;
use unit::records::{Sensitivity, Stateful};
use unit::shelf::{Shelf, Version};

/// The name of the Agent kind a founding declares.
pub(crate) const AGENT: &str = "Agent";

/// A failure as the text a test returns.
pub(crate) fn shown<T: std::fmt::Debug>(failure: T) -> String {
    format!("{failure:?}")
}

/// A secret of 32 bytes from two issued ids.
fn secret() -> Vec<u8> {
    id::issue().as_bytes().iter().chain(id::issue().as_bytes().iter()).copied().collect()
}

/// The Agent kind of the project `project`, stating its state by `state` and, when `chosen` names an attribute, that attribute as a
/// sensitive fact the customer chose; with `None`, its state and no other fact.
///
/// # Errors
/// The kind unit's refusal of the kind, shown.
pub(crate) fn agent_kind(state: Uuid, chosen: Option<Uuid>, project: Uuid) -> Result<Version<Agent>, String> {
    let body = Agent::new(state, "active", Sensitivity::NotSensitive, Access::Open).map_err(shown)?;
    let body = match chosen {
        None => body,
        Some(attribute) => body.with(attribute, Sensitivity::Sensitive).map_err(shown)?,
    };
    Ok(Shelf::<Agent>::of(project).declared(AGENT, body).map_err(shown)?.1)
}

/// The private key of the origin that signs at `place`, from `secret`.
pub(crate) fn key_of(place: &Place, secret: &[u8]) -> Result<OriginKey, String> {
    let ids = place.key();
    OriginKey::new(|named: KeyNamed| ids.named(named), secret).map_err(shown)
}

/// A project wall and its declaring act of the Agent kind, sealed: what the founding of a wall under the project carries.
#[derive(Debug)]
pub(crate) struct Project {
    wall: Uuid,
    declaring: Declaring,
}

impl Project {
    /// The project wall `wall`, whose declaring act of its Agent kind, as its wall sealed it, is `declaring`.
    pub(crate) fn of(wall: Uuid, declaring: Declaring) -> Self {
        Self { wall, declaring }
    }
}

/// Where a wall is founded: as its own project, or under the project whose sealed act its founding carries.
#[derive(Debug, Clone)]
pub(crate) enum Placing<'a> {
    /// The wall is its own project: its founding declares the Agent kind (`Carried::declared`).
    Itself,
    /// The wall is a business wall of the project: its founding moves to the project's Agent kind (`Carried::moved`).
    Under(&'a Project),
}

/// A wall founded here: where its key signs, the secret that key is made from, and the project it belongs to (itself, for a project).
#[derive(Debug)]
pub(crate) struct Founded {
    pub(crate) place: Place,
    pub(crate) secret: Vec<u8>,
    pub(crate) project: Uuid,
}

/// The grant of `operation` to the first agent, open to all: what a founding gives each operation unless a test narrows one.
pub(crate) fn open(founding: Founding, operation: Operation) -> Founding {
    founding.granting(operation)
}

/// The founding of the issued wall `wall` as `placing` says, signed by a first key made here and not yet sent: the wall's key and the body
/// the wire carries it by (`WallBody`: the wall, the founding command and the first key). The Agent kind states its state by `state`. The
/// first key the body registers is the key that signs the act, or, when `another` holds a secret, a key made from that secret, which the
/// engine cannot prove the act by. The first agent's grant of each operation is given by `grant`, which adds the grant to the founding, or
/// leaves the operation out, or narrows it (`open` grants it openly): the one place a founding of a wall is made, whatever the grants. When
/// `chosen` names an attribute, the Agent kind also carries it as a sensitive fact (`agent_kind`) and the founding declares it, as bytes,
/// beside the state.
///
/// # Errors
/// A founding act the engine's types refuse, shown.
pub(crate) fn draw(wall: Uuid, state: Uuid, chosen: Option<Uuid>, placing: Placing<'_>, another: Option<&[u8]>, grant: impl Fn(Founding, Operation) -> Founding) -> Result<(Founded, Value), String> {
    let project = match placing {
        Placing::Itself => wall,
        Placing::Under(held) => held.wall,
    };
    let kind = agent_kind(state, chosen, project)?;
    let first = Starting::of_version(&kind).map_err(shown)?;
    let place = Place::new(wall, KeyIds::new(id::issue(), id::issue(), first.unit()), id::issue());
    let secret = secret();
    let mut declarations = vec![contract::state::declared(state).map_err(shown)?];
    if let Some(attribute) = chosen {
        declarations.push(FactDeclaration::parse(&attribute.to_string(), &widest(FactType::Bytes)).map_err(shown)?);
    }
    let carried = match placing {
        Placing::Itself => Carried::declared(wall, &kind, &declarations),
        Placing::Under(held) => Carried::moved(held.wall, &kind, held.declaring.clone(), &declarations),
    }
    .map_err(shown)?;
    let signer = place.signer(key_of(&place, &secret)?, id::issue()).map_err(shown)?;
    let mut founding = Founding::new(signer, String::from("founds the wall"), first, &carried).map_err(shown)?;
    for declaration in declarations {
        founding = founding.declaring(declaration);
    }
    for operation in engine::grant::operations() {
        founding = grant(founding, operation);
    }
    let command = Command::try_from(founding).map_err(shown)?;
    let public = match another {
        None => key_of(&place, &secret)?.public(),
        Some(other) => key_of(&place, other)?.public(),
    };
    let ids = place.key();
    let body = json!({
        "wall": wall.to_string(),
        "command": base64(&Command::encode(&command).map_err(shown)?),
        "key": {
            "origin": ids.named(KeyNamed::Origin).to_string(),
            "id": ids.named(KeyNamed::Id).to_string(),
            "agent": ids.named(KeyNamed::Agent).to_string(),
            "public": base64(&public.bytes()),
        },
    });
    Ok((Founded { place, secret, project }, body))
}
