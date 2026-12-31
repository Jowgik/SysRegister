//! What a developer's arguments ask, from the one listing of the developer's verbs (ADR 0021), and the word an operator's verbs follow.

use crate::args::chosen::{ConsoleNamed, FrontNamed, SecretFrom, Stated};
use crate::args::verbs::verbs;
use base::id::Uuid;
use serve::deploy::Target;

/// The word an operator's verbs follow: `sreg operator keys new --out F`.
pub(crate) const OPERATOR: &str = "operator";

const LOGIN: &str = "login";
const LOGOUT: &str = "logout";
const WHOAMI: &str = "whoami";
const PROJECTS: &str = "projects";
const KEYS: &str = "keys";
const LIST: &str = "list";
const CREATE: &str = "create";
const END: &str = "end";
const DEPLOY: &str = "deploy";

verbs! {
    /// What a developer's arguments ask: a verb and each of its values, typed, made by `Developer::parse`.
    Developer {
        /// `login`: this machine signed in to the console, by a code the person approves there.
        Login [LOGIN] { console: ConsoleNamed = Console },
        /// `logout`: the session ended at the console and taken off this machine.
        Logout [LOGOUT] {},
        /// `whoami`: who the session is, as the console says.
        Whoami [WHOAMI] {},
        /// `projects list`: the projects the person reaches.
        ProjectsList [PROJECTS, LIST] {},
        /// `projects create`: a project ordered of the console.
        ProjectsCreate [PROJECTS, CREATE] { name: String = Name, description: Stated = Description, size: Stated = Size },
        /// `keys list`: a project's keys, with no secret.
        KeysList [KEYS, LIST] { project: Uuid = Project },
        /// `keys create`: a new key of one environment, its secret shown in this answer and no other.
        KeysCreate [KEYS, CREATE] { project: Uuid = Project, environment: Target = Env, name: Stated = Name, reason: Stated = Reason, tag: Stated = Tag, role: Stated = Role },
        /// `keys end`: a key ended.
        KeysEnd [KEYS, END] { project: Uuid = Project, key: Uuid = Id },
        /// `deploy`: the definitions file moved to the environment of the secret key, driven against the product's front.
        Deploy [DEPLOY] <file> { secret: SecretFrom = KeyFile, front: FrontNamed = Front },
    }
}
