//! Declares a wire type with its schema from one list of fields.

/// The schema key of a wire field: the name the wire gives it when it names one, its identifier otherwise.
#[doc(hidden)]
#[macro_export]
macro_rules! wire_key {
    ($field:ident) => { stringify!($field).trim_start_matches("r#") };
    ($field:ident, $wire:literal) => { $wire };
}

/// Declares each wire type once: its struct, which serde reads and writes (no field it does not name is taken), and its schema, which
/// the contract shows (`GET /v1/contract`), written from the same list of fields, so the contract and the types cannot differ (bar 12).
/// A field may name its wire key with `as "name"`, which serde writes and reads in place of its identifier.
#[macro_export]
macro_rules! wire_types {
    ($(
        $(#[$meta:meta])*
        $name:ident { $( $(#[$field_meta:meta])* $field:ident $(as $wire:literal)? : $held:ty => $kind:expr ),+ $(,)? }
    )+) => {
        $(
            $(#[$meta])*
            #[derive(Debug, ::serde::Serialize, ::serde::Deserialize)]
            #[serde(deny_unknown_fields)]
            pub struct $name {
                $( $(#[$field_meta])* $(#[serde(rename = $wire)])? pub $field: $held, )+
            }

            impl $name {
                /// The type's fields and what each holds, as the contract shows them.
                #[must_use]
                pub fn schema() -> ::serde_json::Value {
                    let mut fields = ::serde_json::Map::new();
                    $( let _earlier = fields.insert(String::from($crate::wire_key!($field $(, $wire)?)), $kind.schema()); )+
                    ::serde_json::Value::Object(fields)
                }
            }
        )+
    };
}
