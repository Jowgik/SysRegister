//! The console as the `sreg` command speaks to it (ADR 0005 section 2, ADR 0021 points 2 and 3), and the one place its routes are stated.
//! The command holds no key of the platform: it orders a product or a key of the console, which judges the person's role, signs the act
//! to the front as its own forms do and answers.
//!
//! The routes the console holds today, by Better Auth's device authorization, its sign-out and its bearer sessions:
//!
//! | Route | Body | Answer |
//! | --- | --- | --- |
//! | `POST /api/auth/device/code` | `client_id` | `device_code`, `user_code`, `verification_uri`, `expires_in`, `interval` |
//! | `POST /api/auth/device/token` | `grant_type`, `device_code`, `client_id` | `access_token`; or 400 with `error` (RFC 8628 section 3.5) |
//! | `POST /api/auth/sign-out` | an empty object | `success` |
//! | `GET /api/cli/me` | none | `user` (`id`, `email`, `name`), `client` |
//!
//! The routes the console is to hold beside `/api/cli/me`, each what one of its forms does, for a request with a bearer session alone:
//!
//! | Route | Body | Answer |
//! | --- | --- | --- |
//! | `GET /api/cli/projects` | none | `projects`, each `id` and `name`; `total` |
//! | `POST /api/cli/projects` | `name`; `description`, `size` and `code`, each left out when not stated | `id`, `name` |
//! | `GET /api/cli/projects/{project}/keys` | none | `project`; `keys`, each `key`, `name`, `key_name`, `reason`, `developer`, `tag`, `role`, `environment`, `began`, `ended` |
//! | `POST /api/cli/projects/{project}/keys` | `environment`, `name`, `reason`, `tag`, `role`; `code`, left out when not stated | `key`, `name`, `key_name`, `reason`, `developer`, `tag`, `role`, `environment`, `secret` |
//! | `POST /api/cli/projects/{project}/keys/{key}/end` | an empty object | the key, as the list shows it |
//!
//! Every answer is 200. `environment` is `sandbox` or `production`, `size` is `Small`, `Medium` or `Large`, `began` and `ended` are
//! microseconds, `ended` null while the key stands. A refusal is any other status with `error`, a word for a program, and `says` and
//! `next`, words for the person, and the engine's `code` when the engine refused. The one word the command acts on is
//! `second_factor_required`: the person has an authenticator app and the order held no `code`. It is answered before anything is
//! made, as the forms check the code before they order, so the same order is sent again with the code.

pub mod login;
mod orders;
pub mod route;
pub mod session;
pub mod wire;

pub(crate) use login::{login, logout, whoami};
pub(crate) use orders::{keys_create, keys_end, keys_list, projects_create, projects_list};
