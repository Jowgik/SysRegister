//! The one shape of a key's predefined word: a key's tag and its role are each one of a few words the engine names, or a
//! developer's own text (design.md section 8: "from a predefined list the developer may extend").

/// A word of a key, from one listing: each predefined case once, with its word. The enum, its reading from a text, its word and
/// the walk over its predefined cases are all made from that listing, so a case added there is in each of them.
macro_rules! predefined {
    (
        $(#[$doc:meta])*
        pub enum $ty:ident missing $missing:ident {
            $( $(#[$case_doc:meta])* $case:ident = $word:literal, )+
        }
    ) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $ty {
            $( $(#[$case_doc])* $case, )+
            /// A developer's own, as recorded.
            Owned(String),
        }

        impl $ty {
            /// Every predefined case once, in the order of the listing; a developer's own is none of them.
            pub fn each() -> impl Iterator<Item = Self> {
                [$(Self::$case),+].into_iter()
            }

            /// The case `text` names: a predefined word, or a developer's own text.
            ///
            /// # Errors
            #[doc = concat!("`", stringify!($missing), "` when the text is blank; `KeyMetaTooLong` when it is longer than `META_LONGEST` bytes;")]
            /// `TextHoldsNul` when it holds a NUL character.
            pub fn parse(text: &str) -> Result<Self, crate::refusal::Refusal> {
                match text {
                    $( $word => Ok(Self::$case), )+
                    other => {
                        if base::blank::is_blank(other) {
                            return Err(crate::refusal::Refusal::$missing);
                        }
                        if other.len() > crate::key::tag::META_LONGEST {
                            return Err(crate::refusal::Refusal::KeyMetaTooLong);
                        }
                        let _column = base::text::column(other)?;
                        Ok(Self::Owned(other.to_owned()))
                    }
                }
            }

            /// The case as its one text: the predefined word or the developer's own.
            #[must_use]
            pub fn word(&self) -> &str {
                match self {
                    $( Self::$case => $word, )+
                    Self::Owned(text) => text,
                }
            }

            /// Whether it is a developer's own, recorded on the wall by the key's begin act.
            #[must_use]
            pub const fn is_owned(&self) -> bool {
                matches!(self, Self::Owned(_))
            }
        }
    };
}

pub(super) use predefined;
