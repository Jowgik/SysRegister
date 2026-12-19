//! Which live wall of a database is the platform.

use base::id::Uuid;
use engine::walls::Holds;
use std::collections::BTreeMap;

/// Which live wall is the platform, as the one rule reads it (`Among::of`), with what the caller keeps of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Among<T> {
    /// The platform wall, and what the caller read of it.
    Platform(Uuid, T),
    /// No live wall states the operator's secret, and every live wall was read: the database holds no platform.
    Absent,
    /// A live wall that cannot be read comes before the earliest that states the secret, or none states it and some wall cannot be
    /// read: the platform may be the wall that cannot be read.
    Unreadable,
}

impl<T> Among<T> {
    /// The platform among the live walls `walls`, each with what it holds of the operator's secret: the one rule the front's start
    /// and the host's gate both read it by. A client's body chooses its own attribute ids, so any wall may state this one: the marker
    /// alone does not make a wall the platform. What a client cannot choose is the wall's id, which the engine issues
    /// (`Walls::foundation`, ids sort by their issue), and the order of the foundings: the front founds the platform before it serves
    /// anyone, so the platform is the earliest wall that states the secret, and every later one is a customer's wall that states the
    /// same attribute, left as its own data. A wall issued before it that cannot be read may be the platform, and it a customer's.
    #[must_use]
    pub fn of(walls: BTreeMap<Uuid, Holds<T>>) -> Self {
        let mut unread_before = false;
        for (wall, holds) in walls {
            match holds {
                Holds::Stated(stated) => return if unread_before { Self::Unreadable } else { Self::Platform(wall, stated) },
                Holds::Silent => {}
                Holds::Unreadable => unread_before = true,
            }
        }
        if unread_before { Self::Unreadable } else { Self::Absent }
    }
}
