//! Parts Hisaab's kinds, written as a developer writes them in the definitions file (founder, 2026-11-28: the codebase must model
//! the whole of Yardik and Parts Hisaab with the kinds and atoms): a part, a party (customer or supplier), an invoice, the line that
//! joins an invoice to its part, and the operation that adds a line. No block: the relation is a membership node and the action an
//! operation kind. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::id;
use contract::definitions::{Declared, Definitions};
use contract::names::Names;
use support::failure::Failure;

/// Parts Hisaab's model of 2026-11-28, five kinds: the part and the parties it is sold to, the invoice, the line joining them, and
/// the operation that adds a line to an invoice.
const PARTS: &str = r#"{
  "kinds": [
    {
      "name": "Item",
      "atom": "entity",
      "access": "open",
      "state": "item_status",
      "first": "available",
      "steps": [{"from": "available", "to": "discontinued"}],
      "facts": [
        {"name": "item_status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 12, "format": ["letter"], "choices": {"only": ["available", "discontinued"]}}},
        {"name": "sku", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 24, "format": ["letter", "digit"], "choices": "any"}},
        {"name": "price", "sensitive": false, "required": false, "limits": {"type": "amount", "least": 0, "most": 9000000000000000000}}
      ]
    },
    {
      "name": "Party",
      "atom": "entity",
      "access": "open",
      "state": "party_status",
      "first": "active",
      "steps": [{"from": "active", "to": "blocked"}],
      "facts": [
        {"name": "party_status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 7, "format": ["letter"], "choices": {"only": ["active", "blocked"]}}},
        {"name": "party_kind", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 8, "format": ["letter"], "choices": {"only": ["customer", "supplier"]}}},
        {"name": "party_name", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 60, "format": ["letter", "digit", "space"], "choices": "any"}}
      ]
    },
    {
      "name": "Invoice",
      "atom": "entity",
      "access": "open",
      "state": "invoice_status",
      "first": "open",
      "steps": [{"from": "open", "to": "paid"}, {"from": "open", "to": "cancelled"}],
      "facts": [
        {"name": "invoice_status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 9, "format": ["letter"], "choices": {"only": ["open", "paid", "cancelled"]}}},
        {"name": "total", "sensitive": true, "required": false, "limits": {"type": "amount", "least": 0, "most": 9000000000000000000}}
      ]
    },
    {
      "name": "Line",
      "atom": "membership",
      "access": "open",
      "state": "line_status",
      "first": "open",
      "steps": [],
      "facts": [
        {"name": "line_status", "sensitive": false, "required": true, "limits": {"type": "text", "shortest": 1, "longest": 4, "format": ["letter"], "choices": {"only": ["open"]}}}
      ],
      "membership": {
        "node_states": ["open"],
        "member_states": ["available", "open"],
        "member_kinds": ["Invoice", "Item"],
        "counts": [
          {"node_state": "open", "member_state": "available", "per_node": {"type": "at_most", "n": 1}, "per_member": {"type": "any"}},
          {"node_state": "open", "member_state": "open", "per_node": {"type": "at_most", "n": 1}, "per_member": {"type": "any"}}
        ],
        "pairs": "once",
        "duplicates": "refused",
        "direction": "flat"
      }
    },
    {
      "name": "AddLine",
      "atom": "operation",
      "access": "open",
      "state": "line_status",
      "first": "open",
      "steps": [],
      "facts": [],
      "operation": {
        "name": "AddLine",
        "grant": "join",
        "parameters": [
          {"name": "invoice", "type": {"unit": "Invoice"}},
          {"name": "item", "type": {"unit": "Item"}},
          {"name": "line_state", "type": "text"}
        ],
        "steps": [
          {"join": {"kind": "Line", "first": "invoice", "others": ["item"], "facts": [{"fact": "line_status", "parameter": "line_state"}]}}
        ],
        "attributes": []
      }
    }
  ]
}"#;

fn compiled() -> Result<contract::definitions::Compiled, Failure> {
    let names = Names::of(id::issue());
    Definitions::parse(PARTS).map_err(|refused| Failure::from(refused).within("parse"))?.compile(&names, PARTS).map_err(|refused| Failure::from(refused).within("compile"))
}

/// Parts Hisaab's five kinds are built from one file, with the line as its one node and the line's maker as its one operation.
#[test]
fn correct_parts_hisaabs_kinds_are_built_from_one_file() -> Result<(), Failure> {
    let compiled = compiled()?;
    let names: Vec<&str> = compiled.kinds().iter().map(Declared::name).collect();
    let classes: Vec<String> = compiled.kinds().iter().map(|kind| format!("{:?}", kind.class())).collect();
    let want = ["Item", "Party", "Invoice", "Line", "AddLine"];
    let want_classes = ["Entity", "Entity", "Entity", "Membership", "Operation"];
    if names == want && classes == want_classes {
        Ok(())
    } else {
        Err(Failure::unequal("the kinds and their classes", &(want, want_classes), &(names, classes)))
    }
}
