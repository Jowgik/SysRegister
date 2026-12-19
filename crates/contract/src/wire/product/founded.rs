//! Is a product founded with its project wall.

use crate::wire::factor::body::FactorBody;
use crate::wire::product::issue::Issue;
use crate::wire::wall_founding::WallFounding;

/// A product founded with its project wall.
#[derive(Debug)]
pub struct Founded {
    /// Whose id the product is started under.
    pub(super) id: Issue,
    /// Its project wall (live database).
    pub(super) project: WallFounding,
    /// Its live wall (live database), when the request founds it.
    pub(super) live: Option<WallFounding>,
    /// The developer's sandbox wall (sandbox database), when the request founds it.
    pub(super) sandbox: Option<WallFounding>,
    /// The portal's word on a second factor, for the project wall.
    pub(super) second_factor: Option<FactorBody>,
}

impl Founded {
    /// Whose id the product is started under.
    #[must_use]
    pub fn id(&self) -> Issue {
        self.id.clone()
    }

    /// Its walls' foundings, given up to be founded: the project wall, and the live wall and the developer's sandbox wall when the
    /// request carries them, in that order, then the portal's word on a second factor when it sent one.
    #[must_use]
    pub fn into_walls(self) -> (WallFounding, Option<WallFounding>, Option<WallFounding>, Option<FactorBody>) {
        (self.project, self.live, self.sandbox, self.second_factor)
    }
}
