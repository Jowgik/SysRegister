//! Runs the command the arguments name.

use crate::args::Ask;
use crate::key::KeyFile;
use crate::key_file_cli::KeyFileCli;
use crate::{Failure, deploy, verify};
use serde_json::Value;
use std::io::Read;
use std::path::Path;

/// The command `args` names, run; `stdin` is read by `sign-platform` only. The JSON it prints is returned.
///
/// # Errors
/// `Usage` for arguments of no command; the key file's failures; the engine's refusal of what was asked.
pub fn run(args: &[String], stdin: impl Read) -> Result<Value, Failure> {
    Ask::parse(args)?.run(stdin)
}

impl Ask {
    /// The command run, each by the key file it names.
    fn run(self, stdin: impl Read) -> Result<Value, Failure> {
        let file = |key: &str| KeyFile::read(Path::new(key));
        match self {
            Self::KeysNew { out, place } => KeyFile::new_at(&out, place),
            Self::KeysPlace { key, place } => KeyFile::place_at(&key, &place),
            Self::SignPlatform { key, method, path, claim } => file(&key)?.sign_platform(&method, &path, claim, stdin),
            Self::Factor { key, wall, at, claim } => file(&key)?.factor(wall, at, claim),
            Self::Found { key, wall } => KeyFile::found_at(&key, wall),
            Self::FoundUnder { key, wall, project, front } => deploy::found_under(&key, wall, project, &front),
            Self::Deploy { key, file: definitions, to, front, project, wall } => deploy::deploy(&file(&key)?, &deploy::Request::of(&definitions, &to, &front, project, wall)),
            Self::Start { key, wall, project, claim } => file(&key)?.start(wall, project, claim),
            Self::Read { key, wall, unit, claim } => file(&key)?.read_of(wall, unit, claim),
            Self::Outcome { key, wall, transaction, claim } => file(&key)?.outcome(wall, transaction, claim),
            Self::BeginKey { key, wall, new, claim } => file(&key)?.begin_key(wall, &new, claim),
            Self::EndKey { key, wall, ended, claim } => file(&key)?.end_key(wall, ended, claim),
            Self::VerifyHead { sealer, head } => verify::head(&sealer, &head),
            Self::VerifyChain { sealer, head, history } => verify::chain(&sealer, &head, &history),
            Self::VerifyDeclaring { sealer, declaring } => verify::declaring(&sealer, &declaring),
        }
    }
}
