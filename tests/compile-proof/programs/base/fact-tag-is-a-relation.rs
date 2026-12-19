// expect: E0599 no variant, associated function, or constant named `Id` found for enum `FactType` in the current scope
// The stored tag of a fact has no relation case either: tag number 1 was it and is never given again.
pub fn wrong() -> base::fact::FactType { base::fact::FactType::Id }
