//! What the console's routes answer, each read into its own type: a field the command does not know is passed, one it needs and does not
//! find is a reply of another route.

use serde::{Deserialize, Serialize};

/// A device code and what the person does with it. The device code signs in whoever polls with it, so none of this is shown but the
/// person's own code and the page.
#[derive(Deserialize)]
pub struct DeviceAuthorization {
    pub(super) device_code: String,
    pub(super) user_code: String,
    pub(super) verification_uri: String,
    pub(super) expires_in: u64,
    pub(super) interval: u64,
}

impl std::fmt::Debug for DeviceAuthorization {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeviceAuthorization")
    }
}

/// Who the session is.
#[derive(Debug, Deserialize, Serialize)]
pub struct Me {
    pub(super) user: Person,
    pub(super) client: Option<String>,
}

/// A person of the console.
#[derive(Debug, Deserialize, Serialize)]
pub struct Person {
    pub(super) id: String,
    pub(super) email: String,
    pub(super) name: String,
}

/// The projects a person reaches.
#[derive(Debug, Deserialize, Serialize)]
pub struct Projects {
    pub(super) projects: Vec<Project>,
    pub(super) total: u64,
}

/// A project.
#[derive(Debug, Deserialize, Serialize)]
pub struct Project {
    pub(super) id: String,
    pub(super) name: String,
}

/// The keys of a project.
#[derive(Debug, Deserialize, Serialize)]
pub struct Keys {
    pub(super) project: String,
    pub(super) keys: Vec<ProjectKey>,
}

/// A key as the project's engine holds it: no secret is in it. The metadata fields are left out for a key begun before keys
/// carried metadata.
#[derive(Debug, Deserialize, Serialize)]
pub struct ProjectKey {
    pub(super) key: String,
    pub(super) name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) key_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) developer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) role: Option<String>,
    pub(super) environment: String,
    pub(super) began: i64,
    pub(super) ended: Option<i64>,
}

/// A key just made, with its secret: read from the one answer that holds it and printed once. Its `Debug` names no secret.
#[derive(Deserialize, Serialize)]
pub struct MadeKey {
    pub(super) key: String,
    pub(super) name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) key_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) developer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) role: Option<String>,
    pub(super) environment: String,
    pub(super) secret: String,
}

impl std::fmt::Debug for MadeKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MadeKey")
    }
}
