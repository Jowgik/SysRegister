//! Makes a command's verbs from one listing.

/// An enum of verbs, its parse and its usage, from one listing: each verb's words, the one value it takes with no flag when it takes
/// one, and each field with its type and its flag. The type names its reading.
macro_rules! verbs {
    ($(#[$said:meta])* $asks:ident { $( $(#[$doc:meta])* $verb:ident [$($word:ident),+] $(<$stated:ident>)? { $($field:ident : $how:ty = $flag:ident),* $(,)? } ),+ $(,)? }) => {
        $(#[$said])*
        #[derive(Debug)]
        pub enum $asks {
            $( $(#[$doc])* $verb {
                $( #[doc = concat!("The `", stringify!($stated), "` stated after the verb's words.")] $stated: String, )?
                $( #[doc = concat!("Read as `", stringify!($how), "` from its `", stringify!($flag), "` flag.")] $field: $how ),*
            } ),+
        }

        impl $asks {
            /// The arguments of one run: the verb its first words name, and each of its fields read from its flag; a flag
            /// of no field of the verb, given twice or without a value, or a needed one missing, is refused `Usage`.
            pub(crate) fn parse(args: &[String]) -> Result<Self, $crate::Failure> {
                let words: Vec<&str> = args.iter().map(String::as_str).collect();
                match words.as_slice() {
                    $( [$($word),+, $($stated,)? rest @ ..] => {
                        let values = &mut $crate::args::given::flags(rest)?;
                        let asked = Self::$verb {
                            $( $stated: String::from(*$stated), )?
                            $( $field: <$how as $crate::args::reading::Reading>::read(values, &$crate::args::flag::Flag::$flag)? ),*
                        };
                        if values.is_empty() { Ok(asked) } else { Err($crate::Failure::Usage) }
                    } )+
                    [] | [_, ..] => Err($crate::Failure::Usage),
                }
            }

            /// How each verb is written, in the listing's order.
            pub(crate) fn usages() -> Vec<String> {
                vec![$( [
                    [$($word),+].join(" "),
                    $( String::from(concat!(" <", stringify!($stated), ">")), )?
                    $( <$how as $crate::args::reading::Reading>::usage(&$crate::args::flag::Flag::$flag) ),*
                ].concat() ),+]
            }
        }
    };
}

pub(crate) use verbs;
