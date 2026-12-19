//! What restoring a wall's carried kind versions came to.

use base::mark::Read as Marked;
use engine::kind_rules::kinds::WallKinds;
use engine::kind_rules::row::Declaration;

/// The result of restoring the wall's carried kind versions: the declarations and kinds in force, or why they did not build.
#[derive(Debug)]
pub enum CarriedBuild {
    Built(Vec<Declaration<Marked>>, WallKinds),
    Refused(String),
}
