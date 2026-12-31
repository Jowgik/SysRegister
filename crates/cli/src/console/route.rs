//! The console's routes, each with its method and its path.

use base::id::Uuid;

/// A route of the console, as `crate::console` states it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    /// A device code asked for.
    DeviceCode,
    /// The session a device code was approved for.
    DeviceToken,
    /// The session ended.
    SignOut,
    /// Who the session is.
    Me,
    /// The projects the person reaches.
    Projects,
    /// A project ordered.
    NewProject,
    /// A project's keys.
    Keys(Uuid),
    /// A key of a project ordered.
    NewKey(Uuid),
    /// A key of a project ended.
    EndKey {
        /// The project.
        project: Uuid,
        /// The key.
        key: Uuid,
    },
}

impl Route {
    /// The method.
    pub(super) const fn method(&self) -> &'static str {
        match self {
            Self::Me | Self::Projects | Self::Keys(_) => "GET",
            Self::DeviceCode | Self::DeviceToken | Self::SignOut | Self::NewProject | Self::NewKey(_) | Self::EndKey { .. } => "POST",
        }
    }

    /// The path.
    pub(super) fn path(&self) -> String {
        match self {
            Self::DeviceCode => String::from("/api/auth/device/code"),
            Self::DeviceToken => String::from("/api/auth/device/token"),
            Self::SignOut => String::from("/api/auth/sign-out"),
            Self::Me => String::from("/api/cli/me"),
            Self::Projects | Self::NewProject => String::from("/api/cli/projects"),
            Self::Keys(project) | Self::NewKey(project) => format!("/api/cli/projects/{project}/keys"),
            Self::EndKey { project, key } => format!("/api/cli/projects/{project}/keys/{key}/end"),
        }
    }
}
