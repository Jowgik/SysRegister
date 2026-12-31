//! The command (founder-rulings.md#transaction, "2. W1"): what a wall's writer is asked to apply, all of it typed. A trigger
//! received from its origin, one transaction (its id, its reason, its paths) and the record rows the transaction produces:
//! the units it starts and the units it changes, each with its facts. A caller states what the rows say; value moves only by
//! the transaction's paths, so no start and no change carries a line of value; the units' own pure functions decide each, and the writer sets the time. Every command is an act
//! (founder-rulings.md#transaction, answer 2): it begins its own node, which holds its trigger, its action and its
//! transaction; the act says what its node states (an approval is a fact of the node). No
//! kind is named (founder-rulings.md#fact-and-unit: "no kinds in the core units."). An act has exactly one trigger, one
//! action and one transaction (docs/design.md, section 4.2): a command is one act, and no type holds a second content.

pub mod act_fact;
mod administering;
mod aimed;
pub mod automation;
mod automation_building;
pub mod beside;
mod body_hash;
/// The stored form of a command, a child of this module so that it names every private field of `Command` and `Content`.
pub mod bytes;
pub mod call_made;
pub mod call_shown;
mod calling;
mod carrying;
pub mod changing;
mod changing_building;
mod command_building;
pub mod content;
mod content_building;
mod content_called;
pub mod declare;
mod declared_effect;
mod declaring_building;
pub mod declaring_command;
pub mod end;
pub mod erasing;
pub mod expanded;
mod expansion;
pub mod fact_ask;
mod fact_statement;
mod founded;
pub mod founding;
mod founding_building;
pub mod founds;
mod grant_node;
mod grants_made;
mod handed_kinds;
mod hash;
pub mod initiated;
mod initiated_key;
pub mod keying;
pub mod new_grant;
mod new_grant_building;
pub mod origination;
pub mod presented;
mod presenting;
mod proving;
pub mod reading;
pub mod realized;
pub mod refusal;
pub mod rehashed;
pub mod renaming;
mod restoring;
pub mod sent;
mod signing;
pub mod standing;
pub mod started;
pub mod starting;
mod starting_building;
mod starting_count;
pub mod stored;
pub mod unparsed;
mod value_id;
pub mod whole;
pub mod written;

pub mod replaying;
pub(crate) use rehashed::Rehashed;
pub(crate) use stored::Stored;

pub use act_fact::{ActFact, ActFacts, Listed};
pub use automation::{Automating, Automation};
pub use beside::Beside;
pub use call_made::CallMade;
pub use call_shown::{Argument, CallShown, ItemShown};
pub use changing::{Changed, Changing};
pub use content::Content;
pub use declare::Declare;
pub use declaring_command::DeclaringCommand;
pub use end::End;
pub use erasing::Erasing;
pub use expanded::Expanded;
pub use fact_ask::FactAsk;
pub use founding::Founding;
pub use founds::Founds;
pub use initiated::Initiated;
pub use keying::Keying;
pub use new_grant::NewGrant;
pub use origination::Origination;
pub use presented::Presented;
pub use reading::Reading;
pub use realized::Realized;
pub use sent::Sent;
pub use standing::Stands;
pub use started::Started;
pub use starting::Starting;
pub use unparsed::{Issued, Unparsed};
pub use whole::Command;
pub use written::Written;
