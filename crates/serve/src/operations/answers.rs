//! What the operations route answers on the wire.

use base::limits::OPERATIONS_AGENTS;
use contract::acts::CodeCountAnswer;
use contract::wire::Kind;
use contract::wire_types;
use std::sync::LazyLock;

/// What `agentsBeyond` counts.
static AGENTS_BEYOND: LazyLock<String> =
    LazyLock::new(|| format!("how many more agents acted than the {OPERATIONS_AGENTS} listed, which are those with the most acts; their acts are in the totals"));

wire_types! {
    /// One agent's acts in an environment over the window.
    AgentOperationsAnswer {
        agent: String => Kind::Id,
        accepted: i64 => Kind::Integer("how many of the agent's acts were accepted"),
        refused: i64 => Kind::Integer("how many of the agent's acts were refused"),
    }

    /// The acts of one environment of a product over the window.
    EnvironmentOperationsAnswer {
        product: String => Kind::Id,
        wall: String => Kind::Id,
        environment: String => Kind::Text("project (the product's definitions), live or sandbox"),
        unread: Option<String> => Kind::OptionalText("the code the wall's open was refused with, so its acts are in no total; null for a wall that was read"),
        accepted: i64 => Kind::Integer("how many acts were accepted; 0 for a wall that was not read"),
        refused: i64 => Kind::Integer("how many acts were refused; 0 for a wall that was not read"),
        codes: Vec<CodeCountAnswer> => Kind::List(CodeCountAnswer::schema),
        agents: Vec<AgentOperationsAnswer> => Kind::List(AgentOperationsAnswer::schema),
        agents_beyond as "agentsBeyond": i64 => Kind::Integer(&AGENTS_BEYOND),
    }

    /// The acts of one product over the window, summed over its environments on the page.
    ProductOperationsAnswer {
        product: String => Kind::Id,
        accepted: i64 => Kind::Integer("how many acts were accepted"),
        refused: i64 => Kind::Integer("how many acts were refused"),
    }

    /// `GET /v1/platform/operations?from={time}&to={time}&limit={n}&after={wall}`: the acts of one page of the environments this front
    /// serves over the window, in the order of their walls' ids (contract 21). Every total is of the page's environments; a page that has
    /// a next is added to it.
    OperationsAnswer {
        from: String => Kind::Text("ISO 8601 UTC second the window starts at, included"),
        to: String => Kind::Text("ISO 8601 UTC second the window ends at, included"),
        total: i64 => Kind::Integer("how many acts were made: accepted and refused together"),
        accepted: i64 => Kind::Integer("how many acts were accepted"),
        refused: i64 => Kind::Integer("how many acts were refused"),
        codes: Vec<CodeCountAnswer> => Kind::List(CodeCountAnswer::schema),
        products: Vec<ProductOperationsAnswer> => Kind::List(ProductOperationsAnswer::schema),
        environments: Vec<EnvironmentOperationsAnswer> => Kind::List(EnvironmentOperationsAnswer::schema),
        next: String => Kind::Text("the wall to send as `after` for the next page, with the same from and to, empty on the last page"),
    }
}
