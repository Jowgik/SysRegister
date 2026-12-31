//! The flags a command takes.

use crate::Failure;
use serve::deploy::Target;

const OUT: &str = "--out";
const KEY: &str = "--key";
const WALL: &str = "--wall";
const ORIGIN: &str = "--origin";
const ID: &str = "--id";
const AGENT: &str = "--agent";
const ACTION: &str = "--action";
const METHOD: &str = "--method";
const PATH: &str = "--path";
const CLAIM: &str = "--claim";
const AT: &str = "--at";
const UNIT: &str = "--unit";
const TRANSACTION: &str = "--transaction";
const ADDED: &str = "--new";
const ENDED: &str = "--ended";
const FILE: &str = "--file";
const TO: &str = "--to";
const FRONT: &str = "--front";
const PROJECT: &str = "--project";
const SEALER: &str = "--sealer";
const HEAD_FILE: &str = "--head";
const HISTORY: &str = "--history";
const DECLARING_FILE: &str = "--declaring";
const PRODUCT: &str = "--product";
const KEY_FILE: &str = "--key-file";
const CONSOLE: &str = "--console";
const NAME: &str = "--name";
const DESCRIPTION: &str = "--description";
const SIZE: &str = "--size";
const ENVIRONMENT: &str = "--env";
const REASON: &str = "--reason";
const TAG: &str = "--tag";
const ROLE: &str = "--role";

/// `Flag`, its read from a pair of arguments and its word, from one listing: each flag once, with its word.
macro_rules! flags {
    ($( $(#[$doc:meta])* $flag:ident = $word:ident ),+ $(,)?) => {
        /// A flag.
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
        pub enum Flag {
            $( $(#[$doc])* $flag ),+
        }

        impl Flag {
            /// The flag and its value one pair of arguments names: each slice length its own arm, a pair of no flag's word refused.
            pub(super) fn of<'a>(pair: &[&'a str]) -> Result<(Self, &'a str), Failure> {
                match pair {
                    $( [$word, value] => Ok((Self::$flag, *value)), )+
                    [] | [_] | [_, _] | [_, _, _, ..] => Err(Failure::Usage),
                }
            }

            /// The flag's word.
            const fn word(&self) -> &'static str {
                match self {
                    $( Self::$flag => $word ),+
                }
            }
        }
    };
}

flags! {
    /// `--out`.
    Out = OUT,
    /// `--key`.
    Key = KEY,
    /// `--wall`.
    Wall = WALL,
    /// `--origin`.
    Origin = ORIGIN,
    /// `--id`.
    Id = ID,
    /// `--agent`.
    Agent = AGENT,
    /// `--action`.
    Action = ACTION,
    /// `--method`.
    Method = METHOD,
    /// `--path`.
    Path = PATH,
    /// `--claim`.
    Claim = CLAIM,
    /// `--at`.
    At = AT,
    /// `--unit`.
    Unit = UNIT,
    /// `--transaction`.
    Transaction = TRANSACTION,
    /// `--new`.
    New = ADDED,
    /// `--ended`.
    Ended = ENDED,
    /// `--file`.
    File = FILE,
    /// `--to`.
    To = TO,
    /// `--front`.
    Front = FRONT,
    /// `--project`.
    Project = PROJECT,
    /// `--sealer`.
    Sealer = SEALER,
    /// `--head`.
    Head = HEAD_FILE,
    /// `--history`.
    History = HISTORY,
    /// `--declaring`.
    Declaring = DECLARING_FILE,
    /// `--product`.
    Product = PRODUCT,
    /// `--key-file`.
    KeyFile = KEY_FILE,
    /// `--console`.
    Console = CONSOLE,
    /// `--name`.
    Name = NAME,
    /// `--description`.
    Description = DESCRIPTION,
    /// `--size`.
    Size = SIZE,
    /// `--env`.
    Env = ENVIRONMENT,
    /// `--reason`.
    Reason = REASON,
    /// `--tag`.
    Tag = TAG,
    /// `--role`.
    Role = ROLE,
}

/// The words `--to` and `--env` take, each its environment's own.
const TARGETS: [&str; 2] = [Target::Sandbox.word(), Target::Production.word()];

impl Flag {
    /// What its value is, as the usage names it: one name, or each word it takes.
    const fn value(&self) -> &'static [&'static str] {
        match self {
            Self::Out | Self::Key => &["F"],
            Self::Wall => &["W"],
            Self::Origin => &["O"],
            Self::Id | Self::Ended => &["K"],
            Self::Agent => &["A"],
            Self::Action => &["X"],
            Self::Method => &["M"],
            Self::Path => &["P"],
            Self::Claim => &["C"],
            Self::At => &["MICROS"],
            Self::Unit => &["U"],
            Self::Transaction => &["T"],
            Self::New => &["F2"],
            Self::File => &["DEFINITIONS"],
            Self::To | Self::Env => &TARGETS,
            Self::Front | Self::Console => &["URL"],
            Self::Project => &["PROJECT"],
            Self::Product => &["PRODUCT"],
            Self::KeyFile => &["SECRET_KEY_FILE"],
            Self::Name => &["NAME"],
            Self::Reason | Self::Description => &["TEXT"],
            Self::Tag => &["TAG"],
            Self::Role => &["ROLE"],
            Self::Size => &["SIZE"],
            Self::Sealer => &["SEALER_KEY_FILE"],
            Self::Head => &["HEAD_FILE"],
            Self::History => &["HISTORY_FILE"],
            Self::Declaring => &["DECLARING_FILE"],
        }
    }

    /// The flag and its value, as the usage shows it.
    pub(super) fn shown(&self) -> String {
        format!("{} {}", self.word(), self.value().join("|"))
    }
}
