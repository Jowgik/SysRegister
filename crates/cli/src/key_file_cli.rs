//! The command's own operations on a key file.

use crate::Failure;
use crate::args::{Claimed, Placement};
use crate::key::{KeyFile, Writing};
use base::id::{self, Uuid};
use contract::founding::{self, Founder};
use contract::place::{KeyIds, Place};
use contract::state::{self, STATE, State};
use contract::wire::{self, Asked};
use engine::command::{Command, Starting};
use serde_json::{Value, json};
use std::io::Read;
use std::path::Path;
use trigger::claim::{Claim, Custom, Received, Signer};
use trigger::key::KeyNamed;

/// A command as the wire carries it: base64 of the engine's stored bytes.
fn encoded(command: &Command) -> Result<String, Failure> {
    Ok(wire::base64(&command.encode().map_err(Failure::refused)?))
}

impl KeyFileCli for KeyFile {
    /// `keys new`: a pair made on this machine, written to `out` with mode 0600; its public half and ids printed. With the
    /// platform's ids (`GET /v1/platform`) the key is placed on the platform wall; without them its agent is named per wall at its
    /// founding.
    fn new_at(out: &str, placement: Placement) -> Result<Value, Failure> {
        let (key, agent) = match placement {
            Placement::On(place) => {
                let ids = place.key();
                let mut key = Self::made(ids.named(KeyNamed::Origin), ids.named(KeyNamed::Id))?;
                key.placed(&place);
                (key, Value::String(ids.named(KeyNamed::Agent).to_string()))
            }
            Placement::Unplaced => (Self::made(id::issue(), id::issue())?, Value::Null),
        };
        key.write(Path::new(out), Writing::New)?;
        Ok(key.shown(agent))
    }

    /// `keys place`: a key file placed on a wall whose ids were issued after the key was made (the portal's key on the platform
    /// wall).
    fn place_at(file: &str, place: &Place) -> Result<Value, Failure> {
        let path = Path::new(file);
        let mut key = Self::read(path)?;
        key.placed(place);
        key.write(path, Writing::Again)?;
        let ids = place.key();
        Ok(json!({"wall": place.wall().to_string(), "origin": ids.named(KeyNamed::Origin).to_string(), "id": ids.named(KeyNamed::Id).to_string(), "agent": ids.named(KeyNamed::Agent).to_string()}))
    }

    /// `found`: the founding act of `wall` (issued by `POST /v1/walls`), signed by the key, as the front's `Founder` makes it:
    /// the first agent started under the Agent kind it declares, every operation granted, the state declared. The key is placed on
    /// the wall with that agent. Printed as the wire's WALL: the wall, the command and the first key.
    fn found_at(file: &str, wall: Uuid) -> Result<Value, Failure> {
        let mut key = Self::read(Path::new(file))?;
        let founder = Founder::of(wall).map_err(Failure::refused)?;
        key.founded_by(Path::new(file), wall, founder)
    }

    /// The founding of `wall` by `founder`, signed by the key and the key placed on the wall, written back to `path`: the wire's WALL.
    fn founded_by(&mut self, path: &Path, wall: Uuid, founder: Founder) -> Result<Value, Failure> {
        let key = self;
        let (origin, id) = key.own();
        let place = Place::new(wall, KeyIds::new(origin, id, founder.agent()), id::issue());
        let declarations = [state::declared(STATE).map_err(Failure::refused)?];
        let command = encoded(&founder.command(key.signer(&place, Claimed::Issued)?, "founds the wall", &declarations).map_err(Failure::refused)?)?;
        key.placed(&place);
        key.write(path, Writing::Again)?;
        Ok(json!({"wall": wall.to_string(), "command": command, "key": key.shown(Value::String(place.key().named(KeyNamed::Agent).to_string()))}))
    }

    /// The proof JSON of the wire form: a claim on `place` over `hash`, signed.
    fn proof(&self, place: &Place, claim: Claimed, hash: [u8; 32]) -> Result<Value, Failure> {
        Ok(wire::ProofBody::shown(&self.received(place, claim, hash)?))
    }

    /// The claim on `place` over `hash`, signed.
    fn received(&self, place: &Place, claim: Claimed, hash: [u8; 32]) -> Result<Received, Failure> {
        let signing = self.signing(place)?;
        let claim = claim.id();
        Claim::new(&signing, |name| place.named(claim, name), hash, Custom::Absent).map_err(Failure::refused)?.sign(&signing).map_err(Failure::refused)
    }

    /// The signer of a command on `place` by the key file's secret (`Place::signer`, the one custom-key form).
    fn signer(&self, place: &Place, claim: Claimed) -> Result<Signer, Failure> {
        place.signer(self.signing(place)?, claim.id()).map_err(Failure::refused)
    }

    /// `sign-platform`: the portal's proof of a platform request, over its method, its path with its query and the body on stdin.
    fn sign_platform<R: Read>(&self, method: &str, path: &str, claim: Claimed, mut stdin: R) -> Result<Value, Failure> {
        let mut body = Vec::new();
        let _read = stdin.read_to_end(&mut body).map_err(|_unread| Failure::InputUnread)?;
        let place = self.only()?;
        wire::ProofBody::claimed(&self.signing(&place)?, &place, claim.id(), method, path, &body).map_err(Failure::refused)
    }

    /// `factor`: the portal's word that a second factor was passed at `at` microseconds, for an act on `wall`.
    fn factor(&self, wall: Uuid, at: i64, claim: Claimed) -> Result<Value, Failure> {
        let hash = wire::Factor::hash(wall, at).map_err(Failure::refused)?;
        Ok(json!({"at": at, "proof": self.proof(&self.only()?, claim, hash)?}))
    }

    /// `start`: a unit of the Agent kind of `project` started stating its first state. A wall holds business data only under a
    /// project that declares its kinds (design.md 4.7, JG1253), so the kind is the project's, which the wall moved to at `found-under`.
    fn start(&self, wall: Uuid, project: Uuid, claim: Claimed) -> Result<Value, Failure> {
        let place = self.place(wall)?;
        let starting = Starting::of_version(&founding::Founder::agent_kind(project).map_err(Failure::refused)?).map_err(Failure::refused)?.stating(State::Active.stated().map_err(Failure::refused)?);
        let unit = starting.unit();
        let command = Command::new(self.signer(&place, claim)?, String::from("starts a unit"), Vec::new()).map_err(Failure::refused)?.starting(starting);
        Ok(json!({"unit": unit.to_string(), "command": encoded(&command)?}))
    }

    /// `read`: the body of `POST /v1/walls/{wall}/reads` for `unit`.
    fn read_of(&self, wall: Uuid, unit: Uuid, claim: Claimed) -> Result<Value, Failure> {
        let hash = Asked::Facts.hash(unit).map_err(Failure::refused)?;
        Ok(json!({"unit": unit.to_string(), "proof": self.proof(&self.place(wall)?, claim, hash)?}))
    }

    /// `outcome`: the proof the `jowgik-proof` header of `GET /v1/walls/{wall}/outcomes/{transaction}` carries.
    fn outcome(&self, wall: Uuid, transaction: Uuid, claim: Claimed) -> Result<Value, Failure> {
        let hash = Asked::Outcome.hash(transaction).map_err(Failure::refused)?;
        Ok(json!({"transaction": transaction.to_string(), "proof": self.proof(&self.place(wall)?, claim, hash)?}))
    }

    /// `begin-key`: a BeginKey act on the wall signed by the key, beginning the key of the file `new` for the same origin and agent;
    /// the new key file is placed on the wall.
    fn begin_key(&self, wall: Uuid, new: &str, claim: Claimed) -> Result<Value, Failure> {
        let place = self.place(wall)?;
        let path = Path::new(new);
        let mut added = Self::read(path)?;
        let (_made_with, id) = added.own();
        let joined = place.clone().with_key(id);
        let command = Command::new(self.signer(&place, claim)?, String::from("begins a key"), Vec::new()).map_err(Failure::refused)?.beginning_key(added.public(&joined)?);
        let encoded = encoded(&command)?;
        added.placed(&joined);
        added.write(path, Writing::Again)?;
        Ok(json!({"command": encoded}))
    }

    /// `end-key`: an EndKey act on the wall signed by the key, ending the key `ended`.
    fn end_key(&self, wall: Uuid, ended: Uuid, claim: Claimed) -> Result<Value, Failure> {
        let command = Command::new(self.signer(&self.place(wall)?, claim)?, String::from("ends a key"), Vec::new()).map_err(Failure::refused)?.ending_key(ended);
        Ok(json!({"command": encoded(&command)?}))
    }
}

/// The `jowgik` command's own operations on a key file, beside the front's one reader and writer (`contract::key_file::KeyFile`):
/// making and placing one, the founding and deploy acts, and the proofs the platform routes read. A trait, not a type that wraps
/// the file (docs/ban.md, ban 17): the front's `KeyFile` is the one owner.
pub(super) trait KeyFileCli {
    fn new_at(out: &str, placement: Placement) -> Result<Value, Failure>;
    fn place_at(file: &str, place: &Place) -> Result<Value, Failure>;
    fn found_at(file: &str, wall: Uuid) -> Result<Value, Failure>;
    fn founded_by(&mut self, path: &Path, wall: Uuid, founder: Founder) -> Result<Value, Failure>;
    fn proof(&self, place: &Place, claim: Claimed, hash: [u8; 32]) -> Result<Value, Failure>;
    fn received(&self, place: &Place, claim: Claimed, hash: [u8; 32]) -> Result<Received, Failure>;
    fn signer(&self, place: &Place, claim: Claimed) -> Result<Signer, Failure>;
    fn sign_platform<R: Read>(&self, method: &str, path: &str, claim: Claimed, stdin: R) -> Result<Value, Failure>;
    fn factor(&self, wall: Uuid, at: i64, claim: Claimed) -> Result<Value, Failure>;
    fn start(&self, wall: Uuid, project: Uuid, claim: Claimed) -> Result<Value, Failure>;
    fn read_of(&self, wall: Uuid, unit: Uuid, claim: Claimed) -> Result<Value, Failure>;
    fn outcome(&self, wall: Uuid, transaction: Uuid, claim: Claimed) -> Result<Value, Failure>;
    fn begin_key(&self, wall: Uuid, new: &str, claim: Claimed) -> Result<Value, Failure>;
    fn end_key(&self, wall: Uuid, ended: Uuid, claim: Claimed) -> Result<Value, Failure>;
}
