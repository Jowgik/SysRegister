//! A fact's limits as the route shows them.

use super::answers::LimitsAnswer;
use super::words::class_name;
use engine::declaration::fact::{Choices, Limits, Parts};

impl LimitsAnswer {
    /// The limits `limits` as words.
    pub(super) fn of(limits: &Limits) -> Self {
        let (low, high) = limits.span();
        match limits.parts() {
            Parts::Spanned => Self { low, high, format: Vec::new(), allowed: Vec::new(), scale: None },
            Parts::Scaled(scale) => Self { low, high, format: Vec::new(), allowed: Vec::new(), scale: Some(scale.digits()) },
            Parts::Formatted(format, choices) => Self {
                low,
                high,
                format: format.iter().map(|class| String::from(class_name(class.clone()))).collect(),
                allowed: match choices {
                    Choices::Any => Vec::new(),
                    Choices::Only(allowed) => allowed.iter().cloned().collect(),
                },
                scale: None,
            },
        }
    }
}
