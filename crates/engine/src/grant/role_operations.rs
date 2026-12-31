//! Which operations a predefined role permits. The role's list lives once in `trigger::key::Role`; this module is its one
//! mapping to the operations of the action atom (design.md section 8: render read (Read), write (Start, State, Retract, Join,
//! Leave, Move), read-write (both), deploy (Declare, End), admin (`BeginKey`, `EndKey`, Grant), erase (Erase); founder, 2026-12-29).
//! A developer's own role is recorded by the key's begin act and its agent's grants name what it may call: the role itself
//! narrows nothing further. Grants still decide every operation: the role is a ceiling on the acting key, never a grant.

use action::operation::Operation;
use trigger::key::Role;

/// Whether `role` permits `operation` for a key holding it.
#[must_use]
pub fn permits(role: &Role, operation: &Operation) -> bool {
    match role {
        Role::Read => read_only(operation),
        Role::Write => write_only(operation),
        Role::ReadWrite => read_only(operation) || write_only(operation) || matches!(operation, Operation::Erase),
        Role::Deploy => deploy_only(operation),
        Role::Admin => admin_only(operation),
        Role::Erase => matches!(operation, Operation::Erase),
        Role::Owned(_) => true,
    }
}

fn read_only(operation: &Operation) -> bool {
    match operation {
        Operation::Read => true,
        Operation::Start
        | Operation::State
        | Operation::Retract
        | Operation::Join
        | Operation::Leave
        | Operation::Move
        | Operation::Declare
        | Operation::End
        | Operation::Found
        | Operation::BeginKey
        | Operation::EndKey
        | Operation::Grant
        | Operation::Erase => false,
    }
}

fn write_only(operation: &Operation) -> bool {
    match operation {
        Operation::Start | Operation::State | Operation::Retract | Operation::Join | Operation::Leave | Operation::Move => true,
        Operation::Read | Operation::Declare | Operation::End | Operation::Found | Operation::BeginKey | Operation::EndKey | Operation::Grant | Operation::Erase => false,
    }
}

fn deploy_only(operation: &Operation) -> bool {
    match operation {
        Operation::Declare | Operation::End => true,
        Operation::Start
        | Operation::State
        | Operation::Retract
        | Operation::Join
        | Operation::Leave
        | Operation::Move
        | Operation::Found
        | Operation::BeginKey
        | Operation::EndKey
        | Operation::Grant
        | Operation::Read
        | Operation::Erase => false,
    }
}

fn admin_only(operation: &Operation) -> bool {
    match operation {
        Operation::BeginKey | Operation::EndKey | Operation::Grant => true,
        Operation::Start
        | Operation::State
        | Operation::Retract
        | Operation::Join
        | Operation::Leave
        | Operation::Move
        | Operation::Declare
        | Operation::End
        | Operation::Found
        | Operation::Read
        | Operation::Erase => false,
    }
}

#[cfg(test)]
mod tests {
    use super::permits;
    use action::operation::Operation;
    use support::failure::Failure;
    use trigger::key::Role;

    #[test]
    fn correct_each_predefined_role_permits_its_operations_and_no_other() -> Result<(), Failure> {
        let all: Vec<Operation> = crate::grant::operations().collect();
        let want = |check: &dyn Fn(&Operation) -> bool| -> Vec<Operation> { all.iter().filter(|operation| check(operation)).cloned().collect() };
        let from = |role: Role| -> Vec<Operation> { all.iter().filter(|operation| permits(&role, operation)).cloned().collect() };
        let want_read = want(&|operation| matches!(operation, Operation::Read));
        let want_write = want(&|operation| matches!(operation, Operation::Start | Operation::State | Operation::Retract | Operation::Join | Operation::Leave | Operation::Move));
        let want_deploy = want(&|operation| matches!(operation, Operation::Declare | Operation::End));
        let want_admin = want(&|operation| matches!(operation, Operation::BeginKey | Operation::EndKey | Operation::Grant));
        let want_erase = want(&|operation| matches!(operation, Operation::Erase));
        let want_read_write = want(&|operation| {
            matches!(
                operation,
                Operation::Read | Operation::Start | Operation::State | Operation::Retract | Operation::Join | Operation::Leave | Operation::Move | Operation::Erase
            )
        });
        for (what, role, expected) in [
            ("read", Role::Read, want_read),
            ("write", Role::Write, want_write),
            ("deploy", Role::Deploy, want_deploy),
            ("admin", Role::Admin, want_admin),
            ("erase", Role::Erase, want_erase),
            ("read-write", Role::ReadWrite, want_read_write),
        ] {
            let held = from(role);
            if held != expected {
                return Err(Failure::unequal("the operations a role permits", &expected, &held).within(what));
            }
        }
        let owned = from(Role::Owned(String::from("auditor")));
        if owned != all {
            return Err(Failure::unequal("a developer's own role, narrowed only by grants", &all, &owned));
        }
        Ok(())
    }
}
