//! The words a refused act is shown by, as the refusal's own unit says them.

use base::refusal::Refusal as UnitRefusal;
use base::words::Said;
use engine::cause::Cause;

fn said_text(said: Said) -> (String, String) {
    match said {
        Said::Own(words) => (String::from(words.says()), String::from(words.next())),
        Said::Passed => (String::new(), String::new()),
    }
}

fn base_said(refusal: UnitRefusal) -> (String, String) {
    said_text(refusal.words())
}

fn record_said(refusal: record::refusal::Refusal) -> (String, String) {
    if let record::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    (String::new(), String::new())
}

fn node_said(refusal: node::refusal::Refusal) -> (String, String) {
    if let node::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    if let node::refusal::Refusal::Record(inner) = refusal {
        return record_said(inner);
    }
    said_text(refusal.words())
}

fn trigger_said(refusal: trigger::refusal::Refusal) -> (String, String) {
    if let trigger::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    if let trigger::refusal::Refusal::Record(inner) = refusal {
        return record_said(inner);
    }
    said_text(refusal.words())
}

fn transaction_said(refusal: transaction::refusal::Refusal) -> (String, String) {
    if let transaction::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    if let transaction::refusal::Refusal::Record(inner) = refusal {
        return record_said(inner);
    }
    said_text(refusal.words())
}

fn operator_said(refusal: operators::refusal::Refusal) -> (String, String) {
    if let operators::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    said_text(refusal.words())
}

fn action_said(refusal: action::refusal::Refusal) -> (String, String) {
    if let action::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    if let action::refusal::Refusal::Node(inner) = refusal {
        return node_said(inner);
    }
    if let action::refusal::Refusal::Transaction(inner) = refusal {
        return transaction_said(inner);
    }
    if let action::refusal::Refusal::Trigger(inner) = refusal {
        return trigger_said(inner);
    }
    if let action::refusal::Refusal::Record(inner) = refusal {
        return record_said(inner);
    }
    said_text(refusal.words())
}

fn unit_said(refusal: unit::refusal::Refusal) -> (String, String) {
    if let unit::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    if let unit::refusal::Refusal::Record(inner) = refusal {
        return record_said(inner);
    }
    if let unit::refusal::Refusal::Action(inner) = refusal {
        return action_said(inner);
    }
    if let unit::refusal::Refusal::Operator(inner) = refusal {
        return operator_said(inner);
    }
    if let unit::refusal::Refusal::Transaction(inner) = refusal {
        return transaction_said(inner);
    }
    said_text(refusal.words())
}

fn declaration_said(refusal: engine::declaration::refusal::Refusal) -> (String, String) {
    if let engine::declaration::refusal::Refusal::Unit(inner) = refusal {
        return base_said(inner);
    }
    if let engine::declaration::refusal::Refusal::Record(inner) = refusal {
        return record_said(inner);
    }
    said_text(refusal.words())
}

fn fact_said(refusal: engine::declaration::refusal::FactRefusal) -> (String, String) {
    if let engine::declaration::refusal::FactRefusal::Declaration(inner) = refusal {
        return declaration_said(inner);
    }
    said_text(refusal.words())
}

fn rule_said(refusal: engine::kind_rules::refusal::Rule) -> (String, String) {
    if let engine::kind_rules::refusal::Rule::Unit(inner) = refusal {
        return unit_said(inner);
    }
    if let engine::kind_rules::refusal::Rule::Node(inner) = refusal {
        return node_said(inner);
    }
    if let engine::kind_rules::refusal::Rule::Firing(inner) = refusal {
        return match inner.words() {
            Some(said) => said_text(said),
            None => (String::new(), String::new()),
        };
    }
    if let engine::kind_rules::refusal::Rule::Action(inner) = refusal {
        return action_said(inner);
    }
    if let engine::kind_rules::refusal::Rule::Seal(inner) = refusal {
        if let seal::refusal::Refusal::Unit(inner) = inner {
            return base_said(inner);
        }
        return (String::new(), String::new());
    }
    said_text(refusal.words())
}

fn scope_said(refusal: engine::grant::refusal::ScopeRefusal) -> (String, String) {
    if let engine::grant::refusal::ScopeRefusal::HoldsNot(inner) = refusal {
        return operator_said(inner);
    }
    said_text(refusal.words())
}

/// A refusal's words and next step, as its own unit says them.
pub(crate) fn cause_said(cause: Cause) -> (String, String) {
    match cause {
        Cause::Unit(refusal) => base_said(refusal),
        Cause::Trigger(refusal) => trigger_said(refusal),
        Cause::Transaction(refusal) => transaction_said(refusal),
        Cause::Record(refusal) => record_said(refusal),
        Cause::Declaration(refusal) => declaration_said(refusal),
        Cause::Fact(refusal) => fact_said(refusal),
        Cause::Node(refusal) => node_said(refusal),
        Cause::Held(refusal) => match refusal.words() {
            Some(said) => said_text(said),
            None => (String::new(), String::new()),
        },
        Cause::Kind(refusal) => rule_said(refusal),
        Cause::Read(refusal) => said_text(refusal.words()),
        Cause::Scope(refusal) => scope_said(refusal),
        Cause::Erase(refusal) => said_text(refusal.words()),
    }
}
