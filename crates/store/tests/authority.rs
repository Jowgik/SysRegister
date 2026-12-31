//! The protected table set, the four roles beside the engine login and the fixed statement shapes of the authority, with no database:
//! one root names every table the store knows, in one order; every role name comes from the product's id alone; every statement's
//! text is built from those closed names and no outside value. Tests use no assert macro (clippy.toml): each returns `Result<(), Failure>`.

use base::id;
use store::authority::{owner, protected, Privilege, Role, Statement};
use store::table::{Kept, Table, Unsealed};
use support::failure::Failure;

/// `what` is not in `text`.
#[track_caller]
fn holds(what: &'static str, text: &str, part: &str) -> Result<(), Failure> {
    if text.contains(part) { Ok(()) } else { Err(Failure::missing(what, &(part, text))) }
}

#[test]
fn ssot_the_protected_set_is_every_table_the_store_names_once_in_name_order() -> Result<(), Failure> {
    let mut wanted: Vec<&'static str> = Table::each()
        .map(Table::name)
        .chain(Unsealed::each().map(|each| each.name()))
        .chain(Kept::each().map(|each| each.name()))
        .collect();
    wanted.sort_unstable();
    let want_len = wanted.len();
    let got = protected();
    if got != wanted {
        return Err(Failure::unequal("the protected tables, every table of the store in name order", &wanted, &got));
    }
    if want_len != 56 {
        return Err(Failure::unequal("the count of protected tables, every store table", &56_usize, &want_len));
    }
    let mut unique = wanted.clone();
    unique.dedup();
    if unique.len() == wanted.len() { Ok(()) } else { Err(Failure::unequal("the distinct protected table names", &wanted.len(), &unique.len())) }
}

#[test]
fn correct_the_four_roles_are_beside_the_engine_login_and_named_from_the_product_alone() -> Result<(), Failure> {
    let product = id::issue();
    let engine = owner(product);
    if engine != engine::logins::role(product) {
        return Err(Failure::unequal("the store's engine login name", &engine::logins::role(product), &engine));
    }
    let roles = Role::each();
    let words: Vec<&str> = roles.iter().map(store::authority::Role::word).collect();
    if words != vec!["app", "framework", "old_client", "direct"] {
        return Err(Failure::unequal("the four role words", &vec!["app", "framework", "old_client", "direct"], &words));
    }
    let mut names = Vec::new();
    for role in roles {
        let name = role.name(product);
        if name == engine || !name.starts_with(&engine) {
            return Err(Failure::unequal("a role named beside the engine login", &engine, &name));
        }
        if names.contains(&name) {
            return Err(Failure::missing("a role name of its own", &name));
        }
        names.push(name);
    }
    Ok(())
}

#[test]
fn immutable_a_role_statement_carries_no_login_and_the_read_grant_alone_is_granted() -> Result<(), Failure> {
    let product = id::issue();
    for role in Role::each() {
        let name = role.name(product);
        let create = Statement::CreateRole { product, role: role.clone() }.text();
        for part in ["CREATE ROLE", "NOLOGIN", "NOSUPERUSER", "NOCREATEDB", "NOCREATEROLE", name.as_str()] {
            holds("the role made with no login", &create, part)?;
        }
        let drop = Statement::DropRole { product, role: role.clone() }.text();
        holds("the role dropped", &drop, "DROP ROLE")?;
        holds("the role's name in its drop", &drop, name.as_str())?;
        let default_revoke = Statement::RevokeDefault { product, role: role.clone() }.text();
        holds("the default privileges taken", &default_revoke, "ALTER DEFAULT PRIVILEGES")?;
        holds("the default privileges taken from the role", &default_revoke, name.as_str())?;
        let default_read = Statement::GrantReadDefault { product, role: role.clone() }.text();
        for part in ["ALTER DEFAULT PRIVILEGES", "GRANT SELECT", name.as_str()] {
            holds("the default read grant", &default_read, part)?;
        }
    }
    for table in protected() {
        for role in Role::each() {
            let name = role.name(product);
            let revoke = Statement::RevokeTable { table, product, role: role.clone() }.text();
            for part in ["REVOKE ALL", table, name.as_str()] {
                holds("every privilege taken from the role", &revoke, part)?;
            }
            let read = Statement::GrantRead { table, product, role: role.clone() }.text();
            for part in ["GRANT SELECT", table, name.as_str()] {
                holds("the read grant given to the role", &read, part)?;
            }
        }
    }
    Ok(())
}

#[test]
fn enforced_the_write_privileges_are_the_four_and_every_verification_shape_carries_closed_names() -> Result<(), Failure> {
    let product = id::issue();
    let words: Vec<&str> = Privilege::writes().iter().map(store::authority::Privilege::word).collect();
    if words != vec!["INSERT", "UPDATE", "DELETE", "TRUNCATE"] {
        return Err(Failure::unequal("the four write privileges checked", &vec!["INSERT", "UPDATE", "DELETE", "TRUNCATE"], &words));
    }
    let role = Role::App;
    let table = protected().first().copied().ok_or_else(|| Failure::missing("a protected table", "the protected set"))?;
    for statement in [
        Statement::PublicTables,
        Statement::DatabaseOwner,
        Statement::TableOwner { table },
        Statement::RoleExists { product, role: role.clone() },
        Statement::RoleHolds { product, role: role.clone(), table, privilege: Privilege::Insert },
        Statement::OwnerHolds { product, table, privilege: Privilege::Select },
    ] {
        let text = statement.text();
        if text.is_empty() {
            return Err(Failure::missing("the text of a fixed query", &statement));
        }
        if !text.contains("FROM") && !text.contains("has_table_privilege") {
            return Err(Failure::missing("a query over a catalog relation", &text));
        }
    }
    let name = role.name(product);
    let held = Statement::RoleHolds { product, role, table, privilege: Privilege::Delete }.text();
    for part in ["has_table_privilege", name.as_str(), table, "DELETE"] {
        holds("the privilege check over the role and the table", &held, part)?;
    }
    let engine = owner(product);
    let owner_held = Statement::OwnerHolds { product, table, privilege: Privilege::Insert }.text();
    for part in ["has_table_privilege", engine.as_str(), table, "INSERT"] {
        holds("the privilege check over the engine login", &owner_held, part)?;
    }
    Ok(())
}

#[test]
fn deterministic_the_same_authority_names_and_statements_twice() -> Result<(), Failure> {
    let product = id::issue();
    let first: Vec<String> = Role::each().into_iter().map(|role| Statement::CreateRole { product, role: role.clone() }.text()).collect();
    let again: Vec<String> = Role::each().into_iter().map(|role| Statement::CreateRole { product, role: role.clone() }.text()).collect();
    if first == again && !first.is_empty() { Ok(()) } else { Err(Failure::unequal("the same role statements twice", &again, &first)) }
}
