//! Yardik's kinds, written as a developer writes them in the definitions file (founder, 2026-11-28: the codebase must model the whole
//! of Yardik and Parts Hisaab with the kinds and atoms): a vehicle, a place, a sale, the deal that joins a sale to its vehicle, and
//! the operation that makes a sale. No block: every relation is a membership node and every action an operation kind. Tests use no
//! assert macro (clippy.toml): each returns `Result<(), Failure>`.

use contract::definitions::{Declared, Definitions};
use contract::names::Names;
use base::id;
use support::failure::Failure;

/// Yardik's model of 2026-11-28, five kinds: what a yard holds, what a sale joins, and the one operation that opens a sale.
const YARDIK: &str = r#"{
  "kinds": [
    {
      "name": "Vehicle",
      "atom": "entity",
      "access": "open",
      "state": "status",
      "first": "unsold",
      "steps": [{"from": "unsold", "to": "reserved"}, {"from": "reserved", "to": "sold"}, {"from": "reserved", "to": "unsold"}],
      "facts": [
        {"name": "status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": {"only": ["unsold", "reserved", "sold"]}}},
        {"name": "vin", "sensitive": false, "required": false, "limits": {"type": "text", "shortest": 1, "longest": 17, "format": ["letter", "digit"], "choices": "any"}},
        {"name": "purchase_price", "sensitive": true, "required": false, "limits": {"type": "amount", "least": 0, "most": 9000000000000000000}}
      ]
    },
    {
      "name": "Place",
      "atom": "entity",
      "access": "open",
      "state": "place_kind",
      "first": "yard",
      "steps": [{"from": "yard", "to": "port"}, {"from": "port", "to": "transit"}, {"from": "transit", "to": "arrived"}],
      "facts": [
        {"name": "place_kind", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": {"only": ["yard", "port", "transit", "arrived"]}}},
        {"name": "name", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 60, "format": ["letter", "digit", "space"], "choices": "any"}}
      ]
    },
    {
      "name": "Sale",
      "atom": "entity",
      "access": "open",
      "state": "sale_status",
      "first": "reserved",
      "steps": [{"from": "reserved", "to": "sold"}, {"from": "reserved", "to": "cancelled"}, {"from": "sold", "to": "cancelled"}],
      "facts": [
        {"name": "sale_status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 9, "format": ["letter"], "choices": {"only": ["reserved", "sold", "cancelled"]}}},
        {"name": "price", "sensitive": true, "required": false, "limits": {"type": "amount", "least": 0, "most": 9000000000000000000}},
        {"name": "rate", "sensitive": true, "required": false, "limits": {"type": "decimal", "scale": 8, "least": 0, "most": 9000000000000000000}}
      ]
    },
    {
      "name": "Deal",
      "atom": "membership",
      "access": "open",
      "state": "deal_status",
      "first": "open",
      "steps": [],
      "facts": [
        {"name": "deal_status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 4, "format": ["letter"], "choices": {"only": ["open"]}}}
      ],
      "membership": {
        "node_states": ["open"],
        "member_states": ["unsold", "reserved", "sold"],
        "member_kinds": ["Sale", "Vehicle"],
        "counts": [
          {"node_state": "open", "member_state": "reserved", "per_node": {"type": "at_most", "n": 1}, "per_member": {"type": "any"}},
          {"node_state": "open", "member_state": "unsold", "per_node": {"type": "at_most", "n": 1}, "per_member": {"type": "any"}},
          {"node_state": "open", "member_state": "sold", "per_node": {"type": "at_most", "n": 1}, "per_member": {"type": "any"}}
        ],
        "pairs": "once",
        "duplicates": "refused",
        "direction": "flat"
      }
    },
    {
      "name": "OpenSale",
      "atom": "operation",
      "access": "open",
      "state": "status",
      "first": "open",
      "steps": [],
      "facts": [],
      "operation": {
        "name": "OpenSale",
        "grant": "start",
        "parameters": [
          {"name": "vehicle", "type": {"unit": "Vehicle"}},
          {"name": "price", "type": "amount"},
          {"name": "deal_state", "type": "text"}
        ],
        "steps": [
          {"start": {"unit": "sale", "kind": "Sale", "facts": [{"fact": "price", "parameter": "price"}]}},
          {"join": {"kind": "Deal", "first": "vehicle", "others": ["sale"], "facts": [{"fact": "deal_status", "parameter": "deal_state"}]}}
        ],
        "attributes": []
      }
    }
  ]
}"#;

fn compiled() -> Result<contract::definitions::Compiled, Failure> {
    let names = Names::of(id::issue());
    Definitions::parse(YARDIK).map_err(|refused| Failure::from(refused).within("parse"))?.compile(&names, YARDIK).map_err(|refused| Failure::from(refused).within("compile"))
}

/// Yardik's five kinds are all built from one file: three entities, the deal node and the operation that opens a sale.
#[test]
fn correct_yardiks_kinds_are_built_from_one_file() -> Result<(), Failure> {
    let compiled = compiled()?;
    let names: Vec<&str> = compiled.kinds().iter().map(Declared::name).collect();
    if names == ["Vehicle", "Place", "Sale", "Deal", "OpenSale"] {
        Ok(())
    } else {
        Err(Failure::unequal("the kinds", &["Vehicle", "Place", "Sale", "Deal", "OpenSale"], &names))
    }
}

/// Every kind the file declares has a body and a class, and the deal is the one membership and the sale's maker the one operation.
#[test]
fn correct_each_kind_carries_its_body_and_class() -> Result<(), Failure> {
    let compiled = compiled()?;
    let mut classes: Vec<String> = Vec::new();
    for kind in compiled.kinds() {
        if kind.body().is_empty() {
            return Err(Failure::missing("body of the kind", kind.name()));
        }
        classes.push(format!("{:?}", kind.class()));
    }
    let want = ["Entity", "Entity", "Entity", "Membership", "Operation"];
    if classes == want {
        Ok(())
    } else {
        Err(Failure::unequal("the classes", &want, &classes))
    }
}
