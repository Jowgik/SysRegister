//! Shows the cause a service file's refusal carries.

use crate::service::Refusal;
use serde_json::error::Category;

/// The word a reply shows for a JSON error's category.
const fn category_word(category: Category) -> &'static str {
    match category {
        Category::Io => "io",
        Category::Syntax => "syntax",
        Category::Data => "data",
        Category::Eof => "eof",
    }
}

impl Refusal {
    /// The cause the refusal carries, typed as the reply shows it: the system's error, the JSON error's category, or the line's number.
    #[must_use]
    pub fn cause(&self) -> Option<serde_json::Value> {
        match self {
            Self::FolderUnset => None,
            Self::LineUnmade(category) => Some(serde_json::json!({"kind": "service_line", "json": category_word(*category)})),
            Self::FolderUnmade(kind) | Self::FileUnopened(kind) | Self::FileUnwritten(kind) | Self::FileUnread(kind) => Some(serde_json::json!({"kind": "service_file", "error": kind.to_string()})),
            Self::LineUnread(fault) => Some(serde_json::json!({"kind": "service_line", "line": fault.line, "json": category_word(fault.category)})),
        }
    }
}
