//! Is the answer that shows a kind's declaring act as its wall sealed it.

use crate::wire::Kind;
use crate::wire_types;

wire_types! {
    /// One fact of a sealed action.
    ActionFactAnswer {
        attribute: String => Kind::Id,
        value_type: i64 => Kind::Integer("the number of the value's type"),
        value: String => Kind::Base64("the value as the unit encodes it"),
    }

    /// The action of a sealed act: its fields and facts, which its leaf covers.
    ActionAnswer {
        id: String => Kind::Id,
        trigger: String => Kind::Id,
        node: String => Kind::Id,
        time: i64 => Kind::Integer("microseconds, the time of the act"),
        kind: String => Kind::Text("the name of the kind the action is realized under"),
        kind_version: i64 => Kind::Integer("the version of that kind"),
        leaf: String => Kind::Base64("the action's leaf, 32 bytes"),
        facts: Vec<ActionFactAnswer> => Kind::List(ActionFactAnswer::schema),
    }

    /// What a commit wrote in one table: how many leaves and their Merkle root.
    EntryAnswer {
        table: String => Kind::Text("the table's name"),
        count: i64 => Kind::Integer("how many leaves the commit wrote in the table"),
        root: String => Kind::Base64("the root of those leaves, 32 bytes"),
    }

    /// The block of the commit: the seal of the act.
    BlockAnswer {
        wall: String => Kind::Id,
        sequence: i64 => Kind::Integer("the commit's number in the wall, from 1"),
        #[serde(skip_serializing_if = "Option::is_none")]
        previous: Option<String> => Kind::OptionalBase64("the head of the block before, 32 bytes; left out for the wall's first block"),
        wall_root: String => Kind::Base64("the wall's root after the commit, 32 bytes"),
        entries: Vec<EntryAnswer> => Kind::List(EntryAnswer::schema),
        head: String => Kind::Base64("the block's head, 32 bytes"),
    }

    /// The proof of the action's leaf among the leaves the commit wrote in the actions table.
    ProofAnswer {
        index: i64 => Kind::Integer("the leaf's place among the table's leaves of the commit, from 0"),
        size: i64 => Kind::Integer("how many leaves the proof's tree holds"),
        path: Vec<String> => Kind::Base64List("a sibling hash of the path, bottom up, 32 bytes"),
    }

    /// `GET /v1/walls/{wall}/kinds/{kind}/declaring`: the act of the wall that carried the kind in force, as the wall sealed it.
    DeclaringAnswer {
        wall: String => Kind::Id,
        kind: String => Kind::Text("the name of the kind asked for"),
        version: i64 => Kind::Integer("the version of the kind in force"),
        transaction: String => Kind::Id,
        action: ActionAnswer => Kind::Object(ActionAnswer::schema),
        block: BlockAnswer => Kind::Object(BlockAnswer::schema),
        proof: ProofAnswer => Kind::Object(ProofAnswer::schema),
        signature: String => Kind::Base64("the sealer's Ed25519 signature of the block's head, 64 bytes"),
        encoded: String => Kind::Base64("the whole sealed act as the record writes it, which a wall carries to be founded or moved under the project"),
    }
}
