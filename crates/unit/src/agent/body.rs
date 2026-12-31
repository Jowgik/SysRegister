//! An agent kind as the body of a kind version.

use crate::access::Access;
use crate::agent::kind::Agent;
use crate::records::Facets;
use crate::refusal::Refusal;
use crate::shelf::{Body, Class};
use base::codec::{Put, Take};

impl Body for Agent {
    const CLASS: Class = Class::Agent;

    fn put(&self, out: &mut Vec<u8>) {
        out.number(self.access.number());
        self.facets.put(out);
        self.facets.rules().put(out);
        self.facets.put_marks(out);
    }

    /// The kind's start and each step are one act each, which the `shelf` proofs show fit at compile time; an agent moves no value
    /// and its facts are stated across acts, so nothing of an agent kind is left that one act could not hold.
    fn satisfiable(&self) -> Result<(), Refusal> {
        Ok(())
    }

    fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let access = Access::from_number(input.number()?)?;
        let mut agent = Self { facets: Facets::get(input)?, access };
        agent.facets.get_rules(input)?;
        if !input.ended() {
            let extension = input.count()?;
            if extension != 0 {
                return Err(Refusal::from(T::malformed()));
            }
            agent.facets.get_marks(input)?;
        }
        Ok(agent)
    }
}
