//! What an operator's arguments ask, from the one listing of the operator's verbs: the `jowgik` command's, and `sreg operator`'s.

use crate::args::claimed::Claimed;
use crate::args::placement::Placement;
use crate::args::verbs::verbs;
use crate::http::{Front, Under};
use base::id::Uuid;
use contract::place::Place;
use serve::deploy::Target;

const KEYS: &str = "keys";
const NEW: &str = "new";
const PLACE: &str = "place";
const SIGN_PLATFORM: &str = "sign-platform";
const FACTOR: &str = "factor";
const FOUND: &str = "found";
const FOUND_UNDER: &str = "found-under";
const DEPLOY: &str = "deploy";
const START: &str = "start";
const READ: &str = "read";
const OUTCOME: &str = "outcome";
const BEGIN_KEY: &str = "begin-key";
const END_KEY: &str = "end-key";
const VERIFY: &str = "verify";
const HEAD: &str = "head";
const CHAIN: &str = "chain";
const DECLARING: &str = "declaring";

verbs! {
    /// What an operator's arguments ask: a verb and each of its values, typed, made by `Ask::parse`.
    Ask {
        /// `keys new`: a pair made here, placed on a wall when the wall's ids are given.
        KeysNew [KEYS, NEW] { out: String = Out, place: Placement = Wall },
        /// `keys place`: a key file placed on a wall.
        KeysPlace [KEYS, PLACE] { key: String = Key, place: Place = Wall },
        /// `sign-platform`: the portal's proof of a platform request, its body on stdin.
        SignPlatform [SIGN_PLATFORM] { key: String = Key, method: String = Method, path: String = Path, claim: Claimed = Claim },
        /// `factor`: the portal's word on a second factor.
        Factor [FACTOR] { key: String = Key, wall: Uuid = Wall, at: i64 = At, claim: Claimed = Claim },
        /// `found`: a wall's founding act.
        Found [FOUND] { key: String = Key, wall: Uuid = Wall },
        /// `found-under`: a wall's founding act under the project `project`, whose sealed act of its Agent kind the front at `front`
        /// gives, the project's wall reached under its product when one is given.
        FoundUnder [FOUND_UNDER] { key: String = Key, wall: Uuid = Wall, project: Uuid = Project, front: Front = Front, under: Under = Product },
        /// `deploy`: the definitions file moved to the sandbox or production wall of the project, driven against the front at `front`,
        /// the walls reached under their product when one is given.
        Deploy [DEPLOY] { key: String = Key, file: String = File, to: Target = To, front: Front = Front, under: Under = Product, project: Uuid = Project, wall: Uuid = Wall },
        /// `start`: a unit of the Agent kind of the project `project` started on the wall, which is founded under it.
        Start [START] { key: String = Key, wall: Uuid = Wall, project: Uuid = Project, claim: Claimed = Claim },
        /// `read`: a read of a unit's facts.
        Read [READ] { key: String = Key, wall: Uuid = Wall, unit: Uuid = Unit, claim: Claimed = Claim },
        /// `outcome`: a read of a transaction's outcome.
        Outcome [OUTCOME] { key: String = Key, wall: Uuid = Wall, transaction: Uuid = Transaction, claim: Claimed = Claim },
        /// `begin-key`: a key begun on a wall.
        BeginKey [BEGIN_KEY] { key: String = Key, wall: Uuid = Wall, new: String = New, claim: Claimed = Claim, name: crate::args::chosen::Stated = Name, reason: crate::args::chosen::Stated = Reason, tag: crate::args::chosen::Stated = Tag, role: crate::args::chosen::Stated = Role },
        /// `end-key`: a key ended on a wall.
        EndKey [END_KEY] { key: String = Key, wall: Uuid = Wall, ended: Uuid = Ended, claim: Claimed = Claim },
        /// `verify head`: a signed head held to the sealer's public key, on this machine.
        VerifyHead [VERIFY, HEAD] { sealer: String = Sealer, head: String = Head },
        /// `verify chain`: a wall's exported chain walked against a signed head, on this machine.
        VerifyChain [VERIFY, CHAIN] { sealer: String = Sealer, head: String = Head, history: String = History },
        /// `verify declaring`: a kind's declaring act proved against the sealer's public key, on this machine.
        VerifyDeclaring [VERIFY, DECLARING] { sealer: String = Sealer, declaring: String = Declaring },
    }
}
