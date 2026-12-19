//! What the arguments ask, from the one listing of the verbs.

use crate::Failure;
use crate::args::claimed::Claimed;
use crate::args::flag::Flag;
use crate::args::given::flags;
use crate::args::placement::Placement;
use crate::args::reading::Reading;
use base::id::Uuid;
use contract::place::Place;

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

/// `Ask`, its parse and the usage, from one listing: each verb's words, and each field with its type and its flag. The type
/// names its reading.
macro_rules! verbs {
    ($( $(#[$doc:meta])* $verb:ident [$($word:ident),+] { $($field:ident : $how:ty = $flag:ident),+ $(,)? } ),+ $(,)?) => {
        /// What the arguments ask: a verb and each of its values, typed, made by `Ask::parse`.
        #[derive(Debug)]
        pub enum Ask {
            $( $(#[$doc])* $verb { $( #[doc = concat!("Read as `", stringify!($how), "` from its `", stringify!($flag), "` flag.")] $field: $how ),+ } ),+
        }

        impl Ask {
            /// The arguments of one run: the verb its first words name, and each of its fields read from its flag; a flag
            /// of no field of the verb, given twice or without a value, or a needed one missing, is refused `Usage`.
            pub(crate) fn parse(args: &[String]) -> Result<Self, Failure> {
                let words: Vec<&str> = args.iter().map(String::as_str).collect();
                match words.as_slice() {
                    $( [$($word),+, rest @ ..] => {
                        let mut values = flags(rest)?;
                        let asked = Self::$verb { $( $field: <$how as Reading>::read(&mut values, Flag::$flag)? ),+ };
                        if values.is_empty() { Ok(asked) } else { Err(Failure::Usage) }
                    } )+
                    [] | [_, ..] => Err(Failure::Usage),
                }
            }
        }

        /// The usage of every verb, in the listing's order.
        pub(crate) fn usage() -> String {
            let verbs: Vec<String> = vec![$( {
                let mut shown = [$($word),+].join(" ");
                $( shown.push_str(&<$how as Reading>::usage(Flag::$flag)); )+
                shown
            } ),+];
            format!("jowgik {}", verbs.join(" | "))
        }
    };
}

verbs! {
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
    /// `found-under`: a wall's founding act under the project `project`, whose sealed act of its Agent kind the front at `front` gives.
    FoundUnder [FOUND_UNDER] { key: String = Key, wall: Uuid = Wall, project: Uuid = Project, front: String = Front },
    /// `deploy`: the definitions file moved to the sandbox or production wall of the project, driven against the front at `front`.
    Deploy [DEPLOY] { key: String = Key, file: String = File, to: String = To, front: String = Front, project: Uuid = Project, wall: Uuid = Wall },
    /// `start`: a unit of the Agent kind of the project `project` started on the wall, which is founded under it.
    Start [START] { key: String = Key, wall: Uuid = Wall, project: Uuid = Project, claim: Claimed = Claim },
    /// `read`: a read of a unit's facts.
    Read [READ] { key: String = Key, wall: Uuid = Wall, unit: Uuid = Unit, claim: Claimed = Claim },
    /// `outcome`: a read of a transaction's outcome.
    Outcome [OUTCOME] { key: String = Key, wall: Uuid = Wall, transaction: Uuid = Transaction, claim: Claimed = Claim },
    /// `begin-key`: a key begun on a wall.
    BeginKey [BEGIN_KEY] { key: String = Key, wall: Uuid = Wall, new: String = New, claim: Claimed = Claim },
    /// `end-key`: a key ended on a wall.
    EndKey [END_KEY] { key: String = Key, wall: Uuid = Wall, ended: Uuid = Ended, claim: Claimed = Claim },
    /// `verify head`: a signed head held to the sealer's public key, on this machine.
    VerifyHead [VERIFY, HEAD] { sealer: String = Sealer, head: String = Head },
    /// `verify chain`: a wall's exported chain walked against a signed head, on this machine.
    VerifyChain [VERIFY, CHAIN] { sealer: String = Sealer, head: String = Head, history: String = History },
    /// `verify declaring`: a kind's declaring act proved against the sealer's public key, on this machine.
    VerifyDeclaring [VERIFY, DECLARING] { sealer: String = Sealer, declaring: String = Declaring },
}
