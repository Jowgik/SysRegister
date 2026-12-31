//! The base crate (founder-rulings.md#what-jowgik-is, 2026-11-13: one crate per atom, flat under crates/): the properties every
//! atom stands on, each defined once, and the tables every closed enum and every refusal enum is numbered and coded by. Each
//! atom crate names these directly (`base::id`, `base::time`, `base::leaf`, `base::blank`, `base::refusal`).

/// Every case of a closed enum and its number, written once: `$number` is a match with no catch-all arm, so a case left out
/// is a build error, and `from_number` (when the table names the refusal of an unknown number, `Refusal::Unknown`) is one
/// match over the same table, so a stored number is read back by no search. No list of the cases is made: a crate above the
/// atoms that needs every case names them in a match of its own with no catch-all arm, so a case added here is a build error
/// there. A number is given once and never moved or reused. Every crate calls it as `base::numbered!`.
///
/// A number that both a stored row and a caller's bytes can hold names two refusals, `Refusal::Unknown | SentUnknown`: the first is
/// `from_number`'s, of a stored number, and `taken` gives the one of the two its source names (`codec::Take::named`).
///
/// A closed enum whose cases carry data is numbered by its own patterns (`data`), in one table: each pattern names a case, or
/// a case and the part of its data that picks its number, with its number and the name of its case. The macro makes from that
/// one table the enum of the cases (`$case_ty`, numbered by the arm above, so a stored number is read back as a case matched
/// whole), the data enum's `case`, one match over the patterns with no catch-all arm, and its `$number`, the number of its
/// case. No enum of the cases is written by hand beside the data enum, so the numbers are written once. A data enum generic over
/// one type is named with it (`Realized<T>`), and its patterns match every `T` alike.
#[macro_export]
macro_rules! numbered {
    (data $ty:ident $(<$generic:ident>)?, $number:ident, $case_ty:ident, $refusal:ident :: $unknown:ident $(| $sent:ident)?, $($pat:pat = $value:literal as $case:ident),+ $(,)?) => {
        #[doc = concat!("The case of a `", stringify!($ty), "` as its number names it, made by `base::numbered!` from the one table of its numbers.")]
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum $case_ty {
            $(
                #[doc = concat!("`", stringify!($pat), "`.")]
                $case,
            )+
        }

        $crate::numbered!($case_ty, number, $refusal::$unknown $(| $sent)?, $($case = $value),+);

        impl $(<$generic>)? $ty $(<$generic>)? {
            /// The case of the value, as its number names it.
            #[must_use]
            pub const fn case(&self) -> $case_ty {
                match self {
                    $($pat => $case_ty::$case),+
                }
            }

            /// The number of the value's case, as a body stores it.
            #[must_use]
            pub const fn $number(&self) -> i64 {
                self.case().number()
            }
        }
    };
    ($ty:ident, $number:ident, $refusal:ident :: $unknown:ident | $sent:ident, $($case:ident = $value:literal),+ $(,)?) => {
        $crate::numbered!($ty, $number, $refusal::$unknown, $($case = $value),+);

        impl $ty {
            /// The case a number read from a body names, whoever the body is from: `T` is its source, which names its own refusal of a
            /// number no case has.
            ///
            /// # Errors
            #[doc = concat!("`", stringify!($unknown), "` for the store's bytes and `", stringify!($sent), "` for a caller's, when no case has the number.")]
            pub fn taken<'a, T: $crate::codec::Take<'a>>(number: i64) -> Result<Self, $refusal> {
                Self::from_number(number).map_err(|stored| T::named(stored, $refusal::$sent))
            }
        }
    };
    ($ty:ident, $number:ident, $refusal:ident :: $unknown:ident,$($case:ident = $value:literal),+ $(,)?) => {
        $crate::numbered!($ty, $number, $($case = $value),+);

        impl $ty {
            /// The case a stored or stated number names: one match over the table.
            ///
            /// # Errors
            #[doc = concat!("`", stringify!($unknown), "` when no case has the number.")]
            pub const fn from_number(number: i64) -> Result<Self, $refusal> {
                match number {
                    $($value => Ok(Self::$case),)+
                    _unknown => Err($refusal::$unknown),
                }
            }
        }
    };
    ($ty:ident, $number:ident, $($case:ident = $value:literal),+ $(,)?) => {
        impl $ty {
            /// The case's number, as the store takes it.
            #[must_use]
            pub const fn $number(&self) -> i64 {
                match self {
                    $(Self::$case => $value),+
                }
            }
        }
    };
}

/// The most digits a code holds: 18 decimal digits always fit an i64.
const CODE_DIGITS_MOST: usize = 18;

/// Why a refusal's code text is no code: `code_number`'s refusal, read only at compile time by the `coded!` table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodeMalformed {
    /// The text is not `JG` and then 3 digits, or 4 to 18 digits with no leading zero.
    NotTheForm,
    /// A character after `JG` is not a decimal digit.
    NotADigit,
}

/// The number a refusal's code is written with, the digits of `JG1020`, 1020. A code is `JG` then the number in 3 to 18 decimal digits: a number below 1,000 is padded with zeros
/// to 3 (`JG056`), any other has no leading zero (`JG1020`), so each number has exactly one code and no two codes read as
/// one number (`JG56`, `JG0056` and `JG0300` are malformed). One home for the conversion. It is read only at compile time,
/// by the `coded!` table, which turns a refusal into a build error, so no refusal has a number made of a malformed code and
/// nothing reads a number at run time from text.
///
/// # Errors
/// `NotTheForm` for text that is not `JG` and 3 to 18 digits in the one form; `NotADigit` for a character that is no digit.
pub const fn code_number(code: &str) -> Result<i64, CodeMalformed> {
    let mut rest = match code.as_bytes() {
        [b'J', b'G', digits @ ..] => match digits {
            [_, _, _] => digits,
            [b'1'..=b'9', _, _, _, ..] if digits.len() <= CODE_DIGITS_MOST => digits,
            _not_one_form => return Err(CodeMalformed::NotTheForm),
        },
        _malformed => return Err(CodeMalformed::NotTheForm),
    };
    let mut number: i64 = 0;
    while let [digit, tail @ ..] = rest {
        let value: i64 = match *digit {
            b'0' => 0,
            b'1' => 1,
            b'2' => 2,
            b'3' => 3,
            b'4' => 4,
            b'5' => 5,
            b'6' => 6,
            b'7' => 7,
            b'8' => 8,
            b'9' => 9,
            _not_a_digit => return Err(CodeMalformed::NotADigit),
        };
        // 18 digits always fit an i64 (CODE_DIGITS_MOST), so neither step overflows; each is checked all the same.
        number = match number.checked_mul(10) {
            Some(shifted) => match shifted.checked_add(value) {
                Some(added) => added,
                None => return Err(CodeMalformed::NotTheForm),
            },
            None => return Err(CodeMalformed::NotTheForm),
        };
        rest = tail;
    }
    Ok(number)
}

/// Every refusal of one enum and its code, a variant of the one enum of codes (`Code`), for every refusal enum of the engine (the
/// atoms, the seal and the engine itself). `code` is a match with no catch-all arm over the same table, so a variant left out of it is
/// a build error, as is a code `Code` does not hold, and `from_number` reads a stored number back by one match over the same table. No
/// list of the refusals is stored (ban 19): a test that checks every code reads the table from the source (tests/ban). A code is given
/// once and never moved or reused.
///
/// - `passes [A = 1, B = 2]` names the variants that hold a refusal of a unit below, passed up whole: each shows that
///   refusal's own code, and its number is its step in the pass path (`Passed`).
/// - `carries [C = base::Code::C]` (left out when there is none) names the variants that hold data of their own: each has one field and one code, and is not
///   read back by `from_number`, which cannot make its data.
/// - The rest are the variants that hold nothing, each with its code; `from_number` reads exactly these.
#[macro_export]
macro_rules! coded {
    (
        $ty:ident passes [$($passed:ident = $step:literal),*]
        $($variant:ident = $code:expr),+ $(,)?
    ) => {
        $crate::coded! { $ty passes [$($passed = $step),*] carries [] $($variant = $code),+ }
    };
    (
        $ty:ident passes [$($passed:ident = $step:literal),*]
        carries [$($carrier:ident = $carried:expr),* $(,)?]
        $($variant:ident = $code:expr),+ $(,)?
    ) => {
        impl $ty {
            /// The refusal of this enum's own that holds no data whose number is `number`: one match over the table, each arm a
            /// variant and the number its code gives at compile time (a guard, as a number made from a code's text cannot be a
            /// pattern). The refusals it passes up and those that carry data are not read back here.
            ///
            /// # Errors
            /// `CodeUnknown` when no refusal of the table has the number, so a reader of many tables asks the next one.
            pub const fn from_number(number: i64) -> Result<Self, $crate::refusal::Refusal> {
                match number {
                    $(own if own == Self::$variant.number() => Ok(Self::$variant),)+
                    _unknown => Err($crate::refusal::Refusal::CodeUnknown),
                }
            }

            /// The refusal's number, the digits of its code, as the store holds it: from the same table as `code`, each read at
            /// compile time, where a malformed code is a build error. A passed-up refusal shows its own number.
            #[must_use]
            pub const fn number(&self) -> i64 {
                match self {
                    $(Self::$passed(passed) => passed.number(),)*
                    $(Self::$carrier(_) => {
                        const GIVEN: $crate::Code = $carried;
                        GIVEN.number()
                    },)*
                    $(Self::$variant => {
                        const GIVEN: $crate::Code = $code;
                        GIVEN.number()
                    }),+
                }
            }

            /// The refusal's code, as a caller and the record show it. A passed-up refusal shows its own code.
            #[must_use]
            pub const fn code(&self) -> &'static str {
                match self {
                    $(Self::$passed(passed) => passed.code(),)*
                    $(Self::$carrier(_) => {
                        const GIVEN: $crate::Code = $carried;
                        GIVEN.text()
                    },)*
                    $(Self::$variant => {
                        const GIVEN: $crate::Code = $code;
                        GIVEN.text()
                    }),+
                }
            }

            /// The refusal's class: its code's own, as the table of codes names it. A passed-up refusal shows its own class.
            #[must_use]
            pub const fn class(&self) -> $crate::RefusalClass {
                match self {
                    $(Self::$passed(passed) => passed.class(),)*
                    $(Self::$carrier(_) => {
                        const GIVEN: $crate::Code = $carried;
                        GIVEN.class()
                    },)*
                    $(Self::$variant => {
                        const GIVEN: $crate::Code = $code;
                        GIVEN.class()
                    }),+
                }
            }
        }

        $crate::passed! { $ty passes [$($passed = $step),*] carries [$($carrier),*] own [$($variant),+] }
    };
}

pub mod amount;
pub mod blank;
pub mod bytes;
pub mod blob;
pub mod code;
pub mod codec;
pub mod decimal;
pub mod ended;
pub mod fact;
pub mod hashed;
pub mod id;
pub mod leaf;
pub mod limits;
pub mod mark;
pub mod passed;
pub mod refusal;
pub mod refusal_class;
pub mod retry;
pub mod signed;
pub mod text;
pub mod time;
pub mod words;

pub use code::Code;
pub use passed::Passed;
pub use refusal_class::RefusalClass;
