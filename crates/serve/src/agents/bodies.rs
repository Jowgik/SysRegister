//! What the read of an agent's keys answers on the wire.

use contract::wire::Kind;
use contract::wire_types;

wire_types! {
    /// One key that signs as the agent, as the wall's rows hold it: no secret is in it.
    AgentKeyAnswer {
        key: String => Kind::Id,
        began: i64 => Kind::Integer("microseconds since 1970 at which the key began"),
        #[serde(skip_serializing_if = "Option::is_none")]
        ended: Option<i64> => Kind::OptionalInteger("microseconds since 1970 at which the key ended, left out while it stands"),
    }

    /// One grant the agent was given: the grant node, the operation it grants and whether the agent holds it now.
    AgentGrantAnswer {
        node: String => Kind::Id,
        operation: i64 => Kind::Integer("the number of the operation the node grants: 1 start, 2 state, 3 retract, 4 join, 5 leave, 6 move, 7 declare, 8 end, 9 found, 10 begin key, 11 end key, 12 grant, 13 read, 14 erase"),
        held: bool => Kind::Flag("true while the agent is a member of the node; false once the grant was taken back"),
    }

    /// `GET /v1/walls/{wall}/agents/{agent}/keys`: every key that signs as the agent, ended ones among them, and every grant it was given.
    AgentKeysAnswer {
        agent: String => Kind::Id,
        keys: Vec<AgentKeyAnswer> => Kind::List(AgentKeyAnswer::schema),
        grants: Vec<AgentGrantAnswer> => Kind::List(AgentGrantAnswer::schema),
    }
}
