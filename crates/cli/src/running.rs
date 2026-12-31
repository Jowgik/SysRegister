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
            Self::FoundUnder { key, wall, project, front, under } => {
                let held = file(&key)?;
                let project = held.place(project)?;
                deploy::found_under(Path::new(&key), held, wall, &project, &front.reached(under))
            }
            Self::Deploy { key, file: definitions, to, front, under, project, wall } => {
                let held = file(&key)?;
                let (project, wall) = (held.place(project)?, held.place(wall)?);
                deploy::deploy(&held, &deploy::Request::of(Path::new(&definitions), to, &front.reached(under), &project, &wall))
            }
            Self::Start { key, wall, project, claim } => {
                let held = file(&key)?;
                held.start(&held.place(wall)?, project, claim)
            }
            Self::Read { key, wall, unit, claim } => {
                let held = file(&key)?;
                held.read_of(&held.place(wall)?, unit, claim)
            }
            Self::Outcome { key, wall, transaction, claim } => {
                let held = file(&key)?;
                held.outcome(&held.place(wall)?, transaction, claim)
            }
            Self::BeginKey { key, wall, new, claim, name, reason, tag, role } => {
                let meta = crate::key_file_cli::metadata(name, reason, tag, role)?;
                file(&key)?.begin_key(wall, &new, claim, meta)
            }
            Self::EndKey { key, wall, ended, claim } => {
                let held = file(&key)?;
                held.end_key(&held.place(wall)?, ended, claim)
            }
            Self::VerifyHead { sealer, head } => Ok(verify::head(&verify::published(&verify::sealer(&sealer)?, &head)?)),
            Self::VerifyChain { sealer, head, history } => verify::chain(&verify::published(&verify::sealer(&sealer)?, &head)?, &history),
            Self::VerifyDeclaring { sealer, declaring } => verify::declaring(&verify::sealer(&sealer)?, &declaring),
        }
    }
}
