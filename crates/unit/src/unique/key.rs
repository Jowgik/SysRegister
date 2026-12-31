//! An ordered list of facts held unique together, with the comparison each fact is compared by.

use crate::refusal::Refusal;
use crate::unique::comparison::Comparison;
use base::codec::{Put, Take};
use base::fact::FactValue;
use base::id::Uuid;
use std::collections::{BTreeMap, BTreeSet};

/// The number written after the first attribute of a key of two or more: no comparison case has it, so a key of one fact writes
/// the bytes a single unique fact always wrote (compatibility, design.md 4.3) and a longer key is told apart from it.
const JOINT: i64 = 3;

/// One fact of a unique key: the attribute and the comparison its value is held by.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UniquePart {
    attribute: Uuid,
    comparison: Comparison,
}

impl UniquePart {
    /// The part of the fact of `attribute`, compared by `comparison`.
    #[must_use]
    pub const fn new(attribute: Uuid, comparison: Comparison) -> Self {
        Self { attribute, comparison }
    }

    /// The attribute the part names.
    #[must_use]
    pub const fn attribute(&self) -> Uuid {
        self.attribute
    }

    /// The comparison the part holds its value by.
    #[must_use]
    pub const fn comparison(&self) -> &Comparison {
        &self.comparison
    }
}

/// One fact's value as a unique key compares it: its type number and the bytes the part's comparison makes of it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UniqueValue {
    tag: i64,
    bytes: Vec<u8>,
}

impl UniqueValue {
    /// The value `value` as `comparison` compares it.
    #[must_use]
    pub fn of(value: &FactValue, comparison: &Comparison) -> Self {
        Self { tag: value.fact_type().number(), bytes: comparison.compared(value) }
    }

    /// The value's type number.
    #[must_use]
    pub const fn tag(&self) -> i64 {
        self.tag
    }

    /// The value's bytes under its part's comparison.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// An ordered list of facts held unique together: two units of one declaration never hold one value of every fact in the list, in
/// the order the kind declares them. A key of one fact is the single unique fact the kind declared before (`UniqueKey::single`),
/// written in the same bytes. The order is part of the key: `[a, b]` and `[b, a]` are two keys. Never empty and never names one
/// attribute twice, so every key holds something and every part is one fact.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct UniqueKey {
    first: UniquePart,
    rest: Vec<UniquePart>,
}

impl UniqueKey {
    /// The key over `parts`, in order.
    ///
    /// # Errors
    /// `UniqueKeyEmpty` for no part; `AttributeRepeated` when one attribute is named twice in the key.
    pub fn new(parts: Vec<UniquePart>) -> Result<Self, Refusal> {
        let mut given = parts.into_iter();
        let first = given.next().ok_or(Refusal::UniqueKeyEmpty)?;
        let rest: Vec<UniquePart> = given.collect();
        let mut seen: BTreeSet<Uuid> = BTreeSet::new();
        let _first = seen.insert(first.attribute());
        for part in &rest {
            if !seen.insert(part.attribute()) {
                return Err(Refusal::AttributeRepeated);
            }
        }
        Ok(Self { first, rest })
    }

    /// The key over `attributes`, in order, each compared exactly.
    ///
    /// # Errors
    /// `UniqueKeyEmpty` for no attribute; `AttributeRepeated` when one attribute is named twice.
    pub fn of(attributes: &[Uuid]) -> Result<Self, Refusal> {
        Self::with_comparison(attributes.iter().map(|attribute| UniquePart::new(*attribute, Comparison::exact())).collect())
    }

    /// The key over `attributes`, in order, each compared by `comparison`.
    ///
    /// # Errors
    /// `UniqueKeyEmpty` for no attribute; `AttributeRepeated` when one attribute is named twice.
    pub fn with_comparison_all(attributes: &[Uuid], comparison: &Comparison) -> Result<Self, Refusal> {
        Self::with_comparison(attributes.iter().map(|attribute| UniquePart::new(*attribute, (*comparison).clone())).collect())
    }

    /// The key over `parts`, in order: the one constructor both `of` and `with_comparison_all` use.
    fn with_comparison(parts: Vec<UniquePart>) -> Result<Self, Refusal> {
        Self::new(parts)
    }

    /// The key of one fact: the single unique fact a kind marked before ordered keys were declared.
    #[must_use]
    pub const fn single(attribute: Uuid, comparison: Comparison) -> Self {
        Self { first: UniquePart::new(attribute, comparison), rest: Vec::new() }
    }

    /// The key with every part compared by `comparison`.
    #[must_use]
    pub fn compared(self, comparison: &Comparison) -> Self {
        let first = UniquePart::new(self.first.attribute(), comparison.clone());
        let rest = self.rest.into_iter().map(|part| UniquePart::new(part.attribute(), comparison.clone())).collect();
        Self { first, rest }
    }

    /// The parts of the key, in order.
    pub fn parts(&self) -> impl Iterator<Item = &UniquePart> + '_ {
        std::iter::once(&self.first).chain(self.rest.iter())
    }

    /// The attributes of the key, in order.
    pub fn attributes(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.parts().map(UniquePart::attribute)
    }

    /// The number of facts in the key.
    #[must_use]
    pub fn len(&self) -> usize {
        self.parts().count()
    }

    /// Whether the key holds no fact; every made key holds one, so never.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.parts().next().is_none()
    }

    /// The first attribute of the key.
    #[must_use]
    pub const fn first_attribute(&self) -> Uuid {
        self.first.attribute()
    }

    /// Whether `attribute` is one fact of the key.
    #[must_use]
    pub fn contains(&self, attribute: Uuid) -> bool {
        self.parts().any(|part| part.attribute() == attribute)
    }

    /// The comparison the key holds `attribute` by, when the key names it.
    #[must_use]
    pub fn comparison(&self, attribute: Uuid) -> Option<&Comparison> {
        for part in self.parts() {
            if part.attribute() == attribute {
                return Some(part.comparison());
            }
        }
        None
    }

    /// Whether the key names the same attributes in the same order as `other`, whatever comparisons they hold.
    #[must_use]
    pub fn same_attributes(&self, other: &Self) -> bool {
        self.len() == other.len() && self.attributes().zip(other.attributes()).all(|(mine, theirs)| mine == theirs)
    }

    /// The tuple `facts` holds for the key, none when the unit holds no value of any fact of the key. Each value is its type number
    /// and the bytes its part's comparison makes of it.
    #[must_use]
    pub fn tuple(&self, facts: &BTreeMap<Uuid, FactValue>) -> Option<Vec<UniqueValue>> {
        let mut values = Vec::with_capacity(self.len());
        for part in self.parts() {
            let value = facts.get(&part.attribute())?;
            values.push(UniqueValue::of(value, part.comparison()));
        }
        Some(values)
    }

    /// The key appended to `out`: one fact writes its attribute and comparison as a single unique fact always wrote; a key of
    /// more writes the marker after its first attribute, its count, and each attribute with its comparison.
    pub(crate) fn put(&self, out: &mut Vec<u8>) {
        if self.rest.is_empty() {
            out.id(self.first.attribute());
            self.first.comparison().put(out);
            return;
        }
        out.id(self.first.attribute());
        out.number(JOINT);
        out.count(self.len());
        self.first.comparison().put(out);
        for part in &self.rest {
            out.id(part.attribute());
            part.comparison().put(out);
        }
    }

    /// The key `put` wrote, read back by its comparison cases.
    ///
    /// # Errors
    /// `ComparisonUnknown` for a comparison or table number no case has; `AttributeRepeated` when one attribute is named twice;
    /// the source's refusal of a malformed body for a marked key that names fewer than two facts or a count that disagrees with what follows.
    pub(crate) fn get<'a, T: Take<'a>>(input: &mut T) -> Result<Self, Refusal> {
        let first_attribute = input.id()?;
        let head = input.number()?;
        if head != JOINT {
            let comparison = Comparison::get_after(head, input)?;
            return Ok(Self::single(first_attribute, comparison));
        }
        let count = input.count()?;
        if count < 2 {
            return Err(Refusal::from(T::malformed()));
        }
        let first = UniquePart::new(first_attribute, Comparison::get(input)?);
        let mut parts = vec![first];
        for _each in 1..count {
            let attribute = input.id()?;
            parts.push(UniquePart::new(attribute, Comparison::get(input)?));
        }
        Self::new(parts)
    }
}

/// What a kind may declare unique: one attribute, an ordered list of attributes, or a `UniqueKey` already made.
pub trait UniqueDeclaration {
    /// The unique key the declaration names.
    ///
    /// # Errors
    /// `UniqueKeyEmpty` for an empty list; `AttributeRepeated` when one attribute is named twice.
    fn unique_key(self) -> Result<UniqueKey, Refusal>;
}

impl UniqueDeclaration for Uuid {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        UniqueKey::of(&[self])
    }
}

impl UniqueDeclaration for UniqueKey {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        Ok(self)
    }
}

impl UniqueDeclaration for &UniqueKey {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        Ok(UniqueKey::clone(self))
    }
}

impl UniqueDeclaration for &[Uuid] {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        UniqueKey::of(self)
    }
}

impl<const N: usize> UniqueDeclaration for [Uuid; N] {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        UniqueKey::of(&self)
    }
}

impl<const N: usize> UniqueDeclaration for &[Uuid; N] {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        UniqueKey::of(self)
    }
}

impl UniqueDeclaration for Vec<Uuid> {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        UniqueKey::of(&self)
    }
}

impl UniqueDeclaration for &Vec<Uuid> {
    fn unique_key(self) -> Result<UniqueKey, Refusal> {
        UniqueKey::of(self)
    }
}
