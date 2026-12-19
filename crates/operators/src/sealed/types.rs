//! The list of the types the operators are defined for.

use super::closed::Sealed;
use crate::span::{AmountSpan, TimeSpan};
use base::decimal::Decimal;
use base::id::Uuid;

impl Sealed for i64 {}
impl Sealed for bool {}
impl Sealed for str {}
impl Sealed for [u8] {}
impl Sealed for Uuid {}
impl Sealed for TimeSpan {}
impl Sealed for AmountSpan {}
impl Sealed for Decimal {}
