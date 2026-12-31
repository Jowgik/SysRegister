//! What the kinds route answers on the wire.

use contract::updates::UpdateAnswer;
use contract::wire::Kind;
use contract::wire_types;
use serde_json::Value;

wire_types! {
    /// The limits a fact is declared with: the span, and for a text its character classes and allowed values, for a decimal its scale.
    LimitsAnswer {
        low: i64 => Kind::Integer("the low limit as the declaration holds it: a time's micros, an amount's minor units, a length or a number"),
        high: i64 => Kind::Integer("the high limit, as the low one"),
        format: Vec<String> => Kind::TextList("a character class a text admits: digit, letter, space, punctuation, line_break, tab, symbol, mark or unicode_punctuation; none for another type"),
        allowed: Vec<String> => Kind::TextList("a value a text is limited to; none when any value its format and length admit is allowed"),
        #[serde(skip_serializing_if = "Option::is_none")]
        scale: Option<i64> => Kind::OptionalInteger("the digits after the point a decimal holds; left out for another type"),
    }

    /// One fact a kind describes for its units: the attribute, the name its developer gave it, its declared type and limits, and whether
    /// the fact is personal data.
    KindFactAnswer {
        attribute: String => Kind::Id,
        name: Option<String> => Kind::OptionalText("the fact's name as the declaring act stated it; null for a fact declared before names were stated, never a guess"),
        r#type: Option<String> => Kind::OptionalText("the declared type: time, amount, text, number, decimal, yes_no or bytes; null when the wall holds no declaration"),
        #[serde(skip_serializing_if = "Option::is_none")]
        limits: Option<LimitsAnswer> => Kind::Optional(LimitsAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        required: Option<bool> => Kind::OptionalFlag("true when a start must state the fact; left out when the wall holds no declaration"),
        unique: Option<String> => Kind::OptionalText("how the fact is held unique among its kind's units: exact or ignoring_case; null when it is not unique"),
        sensitive: bool => Kind::Flag("true when the fact is personal data, false when it is not"),
    }

    /// One step of a kind's states: a unit may move from one state to the other.
    TransitionAnswer {
        from: String => Kind::Text("the state the step leaves"),
        to: String => Kind::Text("the state the step reaches"),
    }

    /// One rule over facts: its two sides and its operator, each as the text the contract's words for operands write.
    RuleAnswer {
        left: String => Kind::Text("the left operand, as words: whose fact or what is read"),
        operator: String => Kind::Text("the operator: equal, not_equal, less_than, less_than_or_equal, greater_than, greater_than_or_equal, between, overlaps, disjoint, contains, adjacent or implies"),
        right: String => Kind::Text("the right operand, as words"),
        reads_time: bool => Kind::Flag("true when the rule reads the time of the act, so it is a time guard"),
        form: Value => Kind::Json("the rule in the definitions file's form {left, operator, right}, with fact names where the wall states them and measure ids for holding"),
    }

    /// The value an entity kind declares its units may hold: the measures, and whether a unit may owe and whether it may hold at its start.
    ValueAnswer {
        measures: Vec<String> => Kind::IdList("a measure the units may hold value in"),
        owe: String => Kind::Text("allowed or refused: whether a unit may go below zero"),
        hold: String => Kind::Text("allowed or refused: whether a unit may go above zero"),
    }

    /// The body of a kind of units that have a state: an agent or an entity.
    RecordAnswer {
        access: String => Kind::Text("open when a primitive act may change the kind's units, closed when only an operation may"),
        state: String => Kind::Id,
        first: String => Kind::Text("the state a unit starts in"),
        steps: Vec<TransitionAnswer> => Kind::List(TransitionAnswer::schema),
        rules: Vec<RuleAnswer> => Kind::List(RuleAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<ValueAnswer> => Kind::Optional(ValueAnswer::schema),
    }

    /// How many, on one side of one pair of states.
    CountAnswer {
        lowest: i64 => Kind::Integer("the fewest the count allows"),
        #[serde(skip_serializing_if = "Option::is_none")]
        highest: Option<i64> => Kind::OptionalInteger("the most the count allows; left out when there is no upper bound"),
    }

    /// The count rules of one pair of a node state and a member state.
    PairAnswer {
        node_state: String => Kind::Text("the state of the node"),
        member_state: String => Kind::Text("the state of the member"),
        per_node: CountAnswer => Kind::Object(CountAnswer::schema),
        per_member: CountAnswer => Kind::Object(CountAnswer::schema),
    }

    /// The body of a kind of nodes: its access, the attribute its nodes' state is stated by, its states, its count rules per pair of states,
    /// its pair and duplicate rules, its direction and its rules over a node and its members.
    NodeAnswer {
        access: String => Kind::Text("open when a primitive act may change the kind's nodes and members, closed when only an operation may"),
        state: String => Kind::Id,
        node_states: Vec<String> => Kind::TextList("a state a node of the kind may be in"),
        member_states: Vec<String> => Kind::TextList("a state a member of a node of the kind may be in"),
        counts: Vec<PairAnswer> => Kind::List(PairAnswer::schema),
        pairs: String => Kind::Text("any: a pair of members may share any number of nodes; once: a pair joins once"),
        duplicates: String => Kind::Text("allowed: two nodes may hold the same members; refused: no two nodes hold exactly the same members"),
        direction: String => Kind::Text("flat: every member of a node is alike; nested: one member sits in the outer node beside the inner node"),
        inner: Option<String> => Kind::OptionalText("the kind of a nested kind's inner node, as its declaration names it; null for a flat kind"),
        rules: Vec<RuleAnswer> => Kind::List(RuleAnswer::schema),
    }

    /// One parameter of an operation kind.
    ParameterAnswer {
        name: String => Kind::Text("the parameter's name"),
        holds: String => Kind::Text("a fact's type, or unit of and the name of the kind the argument must be a unit of"),
    }

    /// One step of an operation kind's expansion.
    ExpansionAnswer {
        step: String => Kind::Text("what the step does as the definitions file names it: start, join, join_named, state, retract, leave, transfer or join_into"),
        says: String => Kind::Text("the step as words: the unit or node it names and each fact with the parameter that gives its value"),
        fields: Value => Kind::Json("the step's fields in the definitions file's form, with fact names where the wall states them and the measure id for a transfer's currency"),
    }

    /// The body of an operation kind: its parameters and its expansion into atom steps.
    OperationAnswer {
        parameters: Vec<ParameterAnswer> => Kind::List(ParameterAnswer::schema),
        expansion: Vec<ExpansionAnswer> => Kind::List(ExpansionAnswer::schema),
        guards: Vec<RuleAnswer> => Kind::List(RuleAnswer::schema),
    }

    /// One effect a transaction kind allows.
    EffectAnswer {
        effect: String => Kind::Text("value, fact or membership"),
        number: i64 => Kind::Integer("the effect's number"),
    }

    /// The body of a transaction kind: the effects its acts may have, applied whole or refused whole.
    TransactionAnswer {
        atomicity: String => Kind::Text("whole: an act is applied whole or refused whole"),
        effects: Vec<EffectAnswer> => Kind::List(EffectAnswer::schema),
    }

    /// The end an act gave a kind of the wall.
    KindEndAnswer {
        kind: String => Kind::Text("the kind's name"),
        life: String => Kind::Text("deprecated until its end comes, retired from then on"),
        ends: i64 => Kind::Integer("microseconds, when the kind retires, or when it retired"),
    }

    /// One kind version in force.
    KindAnswer {
        class: i64 => Kind::Integer("the class's number"),
        class_name: String => Kind::Text("the class: entity, membership, operation, transaction, agent or trigger"),
        name: String => Kind::Text("the kind's name"),
        version: i64 => Kind::Integer("the version in force"),
        transaction: String => Kind::Id,
        carried: String => Kind::Text("declared when the wall's own act declared the version, moved when the act moved the wall to the project's version"),
        facts: Vec<KindFactAnswer> => Kind::List(KindFactAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        record: Option<RecordAnswer> => Kind::Optional(RecordAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        node: Option<NodeAnswer> => Kind::Optional(NodeAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        operation: Option<OperationAnswer> => Kind::Optional(OperationAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        transaction_kind: Option<TransactionAnswer> => Kind::Optional(TransactionAnswer::schema),
        #[serde(skip_serializing_if = "Option::is_none")]
        end: Option<KindEndAnswer> => Kind::Optional(KindEndAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/kinds`: every kind of the wall at the version in force.
    KindsAnswer {
        wall: String => Kind::Id,
        kinds: Vec<KindAnswer> => Kind::List(KindAnswer::schema),
    }

    /// A kind a kind version names.
    KindNamedAnswer {
        kind: String => Kind::Text("the name of the kind named"),
        by: Vec<String> => Kind::TextList("how it is named: link (the unit a link joins), link_node (the node that joins them), member (a kind its members may be), rule (a rule over its members reads that kind alone), parameter (a unit parameter's kind), start or join (a step makes one), follows (a trigger follows its units) or calls (a trigger calls it)"),
    }

    /// One version of a kind, the kinds it names and the update that brought it to the wall.
    KindVersionAnswer {
        declared: KindAnswer => Kind::Object(KindAnswer::schema),
        depends_on as "dependsOn": Vec<KindNamedAnswer> => Kind::List(KindNamedAnswer::schema),
        update: UpdateAnswer => Kind::Object(UpdateAnswer::schema),
    }

    /// `GET /v1/walls/{wall}/kinds/{kind}/versions?limit={n}&after={version}`: one page of the kind's versions, latest first, and the
    /// kinds of the wall in force that name it (contract 21).
    KindVersionsAnswer {
        wall: String => Kind::Id,
        kind: String => Kind::Text("the kind's name"),
        versions: Vec<KindVersionAnswer> => Kind::List(KindVersionAnswer::schema),
        dependents: Vec<String> => Kind::TextList("the name of a kind in force on the wall that names this kind"),
        next: String => Kind::Text("the version to send as `after` for the next page, empty on the last page"),
    }
}
