//! The path by which a refusal of a lower unit is passed up.

use crate::refusal;

/// A refusal's pass path beside its code: where a refusal is stored as a number, the number alone does not say which table
/// owns it, as one refusal may be passed up through several enums (`passes [..]` in `coded!`). The path is the step number of
/// each passing variant, from the outer enum down to the table whose own refusal it is: each step is the variant's number in
/// its own enum's step numbering, written once by the `passes [Unit = 1, ..]` clause that makes it, so the path is numbers
/// only and no step is read from text (ban 19). A refusal of the enum's own has the empty path. `passage` gives it and
/// `from_passage` reads the refusal back from the path and the number by one match per step over that enum's numbering, the
/// last the owning table's `from_number`, with no search over tables. `passed!` implements it, for every refusal enum
/// through `coded!`.
pub trait Passed: Sized {
    /// The pass path, as the store holds it beside the number.
    fn passage(&self) -> Vec<i64>;

    /// The refusal a stored pass path and number name: each step a match over this enum's step numbering, the last the
    /// owning table's `from_number`.
    ///
    /// # Errors
    /// `CodeUnknown` when a step has no passing variant of its enum, or the owning table has no refusal of the number (a
    /// refusal that carries data is not read back, as `from_number`).
    fn from_passage(passage: &[i64], number: i64) -> Result<Self, refusal::Refusal>;

    /// The pass path as the store and a leaf hold it beside the number: each step its eight bytes, big-endian, in order; the
    /// empty path is no bytes.
    fn passage_bytes(&self) -> Vec<u8> {
        self.passage().iter().flat_map(|step| step.to_be_bytes()).collect()
    }

    /// The refusal a stored pass path's bytes (`passage_bytes`) and number name, read back through `from_passage`.
    ///
    /// # Errors
    /// `PassageMalformed` when the bytes are not whole steps of eight; as `from_passage`.
    fn from_stored(bytes: &[u8], number: i64) -> Result<Self, refusal::Refusal> {
        let (steps, rest) = bytes.as_chunks::<8>();
        if !rest.is_empty() {
            return Err(refusal::Refusal::PassageMalformed);
        }
        Self::from_passage(&steps.iter().map(|step| i64::from_be_bytes(*step)).collect::<Vec<i64>>(), number)
    }
}

/// The one implementation of `Passed`: `passes [A = 1, B = 2]` numbers the passing variants (a step number is given once
/// and never moved or reused), `carries [..]` and `own [..]` name the rest, whose path is empty. An enum with refusals of its
/// own reads the empty path by its `from_number`; an enum with none (the engine's `Cause`) refuses it. `coded!` calls it for
/// every refusal enum; an enum that only passes refusals up calls it directly as `base::passed!`.
#[macro_export]
macro_rules! passed {
    ($ty:ident passes [] carries [$($carrier:ident),*] own [$($variant:ident),+]) => {
        impl $crate::Passed for $ty {
            fn passage(&self) -> ::std::vec::Vec<i64> {
                ::std::vec::Vec::new()
            }

            fn from_passage(passage: &[i64], number: i64) -> Result<Self, $crate::refusal::Refusal> {
                if passage.is_empty() { Self::from_number(number) } else { Err($crate::refusal::Refusal::CodeUnknown) }
            }
        }
    };
    ($ty:ident passes [$($passed:ident = $step:literal),+] carries [$($carrier:ident),*] own [$($variant:ident),*]) => {
        impl $crate::Passed for $ty {
            fn passage(&self) -> ::std::vec::Vec<i64> {
                match self {
                    $(Self::$passed(passed) => {
                        let mut path = ::std::vec![$step];
                        path.extend($crate::Passed::passage(passed));
                        path
                    })+
                    $(Self::$carrier(_) => ::std::vec::Vec::new(),)*
                    $(Self::$variant => ::std::vec::Vec::new(),)*
                }
            }

            fn from_passage(passage: &[i64], number: i64) -> Result<Self, $crate::refusal::Refusal> {
                match passage.split_first() {
                    None => $crate::passed!(@own number $($variant)*),
                    Some((step, below)) => {
                        $(if *step == $step {
                            return Ok(Self::$passed($crate::Passed::from_passage(below, number)?));
                        })+
                        Err($crate::refusal::Refusal::CodeUnknown)
                    }
                }
            }
        }
    };
    (@own $number:ident) => {
        Err($crate::refusal::Refusal::CodeUnknown)
    };
    (@own $number:ident $($variant:ident)+) => {
        Self::from_number($number)
    };
}
