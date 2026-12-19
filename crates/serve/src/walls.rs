//! Which of the front's two engines holds the walls of an environment.

use crate::front::Front;
use contract::wire::Environment;
use engine::walls::Walls;

impl Front {
    pub(crate) const fn walls(&self, environment: &Environment) -> &Walls {
        match environment {
            Environment::Sandbox => &self.sandbox,
            Environment::Live => &self.live,
        }
    }
}
