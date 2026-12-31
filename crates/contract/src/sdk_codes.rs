//! The code tables of the two SDKs, made from the one enum of refusal codes (`base::Code`): the text of each file, which the program
//! `sdk-codes` (`src/bin/sdk_codes.rs`) writes and `tests/golden/tests/sdk_codes.rs` holds the committed file to. No SDK file writes a code by hand.

/// The TypeScript SDK's table, from the repository's root.
pub const TYPESCRIPT: &str = "sdk/typescript/src/codes.ts";

/// The Python SDK's table, from the repository's root.
pub const PYTHON: &str = "sdk/python/src/sysregister/codes.py";

/// Every code, in the order `base::every_code!` writes them: made by that macro from the enum's own table, so a code added there is in
/// each SDK's table with no line written here.
macro_rules! codes_of_the_table {
    ($($name:ident = $text:literal,)+) => {
        fn every() -> Vec<base::Code> {
            vec![$(base::Code::$name),+]
        }
    };
}

base::every_code!(codes_of_the_table);

/// The text of the TypeScript table.
#[must_use]
pub fn typescript() -> String {
    let lines: String = every().iter().flat_map(|code| ["  ", code.name(), ": \"", code.text(), "\",\n"]).collect();
    format!(
        "// Made by crates/contract/src/sdk_codes.rs from the enum `Code` of crates/base/src/code.rs: never edited by hand.\n\
         // Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.\n\
         \n\
         /** Every refusal code of the engine, under the name of what it means. */\n\
         export const Code = {{\n{lines}}} as const;\n"
    )
}

/// The text of the Python table.
#[must_use]
pub fn python() -> String {
    let lines: String = every().iter().flat_map(|code| ["    ", code.name(), ": Final = \"", code.text(), "\"\n"]).collect();
    format!(
        "\"\"\"Made by crates/contract/src/sdk_codes.rs from the enum `Code` of crates/base/src/code.rs: never edited by hand.\n\
         \n\
         Written again by the program sdk-codes (crates/contract/src/bin/sdk_codes.rs), run at the repository's root.\n\
         \"\"\"\n\
         \n\
         from __future__ import annotations\n\
         \n\
         from typing import Final\n\
         \n\
         \n\
         class Code:\n    \"\"\"Every refusal code of the engine, under the name of what it means.\"\"\"\n\n{lines}"
    )
}
