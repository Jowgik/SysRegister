//! The checks of a refusal held to what they must refuse: another refusal, a value where a refusal was wanted, a code that is not the
//! refusal's, and a refusal where a value was wanted. A check that let one of these pass would pass every test that calls it.

use base::refusal::Refusal;
use engine::kind_rules::judge::Unmodded;
use support::failure::{Failure, same};
use support::row::{good, want, want_coded};
use unit::mods::ModRefusal;

/// The failure inside the step `what`, which every check names.
fn inside<T: std::fmt::Debug>(what: &str, got: Result<T, Failure>) -> Result<Failure, Failure> {
    match got {
        Err(Failure::Within { step, cause }) if format!("{step:?}") == format!("{what:?}") => Ok(*cause),
        other => Err(Failure::missing("failure within its step", &other)),
    }
}

#[test]
fn the_refusal_wanted_passes_and_every_other_answer_fails() -> Result<(), Failure> {
    want("the same refusal", Err::<(), Refusal>(Refusal::CodeUnknown), &Refusal::CodeUnknown)?;
    for got in [Err(Refusal::StoredNull), Ok(())] {
        let failure = inside("another answer", want("another answer", got, &Refusal::CodeUnknown))?;
        let Failure::Unrefused { code, .. } = &failure else {
            return Err(Failure::missing("failure of a refusal wanted", &failure));
        };
        same("the code wanted", *code, Refusal::CodeUnknown.code())?;
    }
    Ok(())
}

#[test]
fn a_code_that_is_not_the_refusals_own_fails() -> Result<(), Failure> {
    let code = Refusal::CodeUnknown.code();
    want_coded("its own code", Err::<(), Refusal>(Refusal::CodeUnknown), &Refusal::CodeUnknown, code)?;
    let failure = inside("another code", want_coded("another code", Err::<(), Refusal>(Refusal::CodeUnknown), &Refusal::CodeUnknown, Refusal::StoredNull.code()))?;
    let Failure::Unequal { got, .. } = &failure else {
        return Err(Failure::missing("failure of two codes", &failure));
    };
    same("the code got", &format!("{got:?}"), &format!("{code:?}"))
}

#[test]
fn a_refusal_where_a_value_was_wanted_fails_with_its_code() -> Result<(), Failure> {
    same("the value made", &good("a value", Ok::<i64, Refusal>(7))?, &7)?;
    let failure = inside("a refusal", good("a refusal", Err::<(), Refusal>(Refusal::StoredNull)))?;
    let Failure::Refused { code, .. } = &failure else {
        return Err(Failure::missing("failure of a refusal", &failure));
    };
    same("the refusal's code", *code, Refusal::StoredNull.code())
}

/// The refusal of a mod passed up with `?`.
fn unmodded() -> Result<(), Failure> {
    Err(Unmodded::Mod(ModRefusal::ChangesNothing))?
}

#[test]
fn a_mods_refusal_a_statements_error_and_a_malformed_code_are_each_kept_whole() -> Result<(), Failure> {
    match unmodded() {
        Err(Failure::Refused { code, .. }) => same("the code of the mod's own refusal", code, ModRefusal::ChangesNothing.code())?,
        other => return Err(Failure::missing("refusal of a mod", &other)),
    }
    let mismatch = || sea_query::error::Error::ColValNumMismatch { col_len: 2, val_len: 1 };
    let failure = Failure::from(mismatch());
    let Failure::Statement { source, .. } = &failure else {
        return Err(Failure::missing("failure of a statement", &failure));
    };
    same("the statement's own error", source, &mismatch())?;
    match base::code_number("JG").map_err(Failure::from) {
        Err(Failure::MalformedCode { source, .. }) => same("the malformed code's own error", &source, &base::CodeMalformed::NotTheForm),
        other => Err(Failure::missing("failure of a malformed code", &other)),
    }
}
