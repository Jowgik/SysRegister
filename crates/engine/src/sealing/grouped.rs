//! Rows grouped under the key each carries.

use crate::refusal::Refusal;
use std::collections::BTreeMap;

/// Rows grouped under the key each carries, with every key a reader asks for seeded where the groups are built: a key with no
/// rows is an empty group, and a key no group was seeded with is refused (`GroupKeyUnexpected`), never read as no rows. A row
/// whose key was not seeded keeps its own group, so a reader of every group (`Rows::orphans`) still meets it.
///
/// The groups are a plain map in the order of its keys, so a walk of them gives a hash the same rows in the same order each time;
/// these are its own methods over `BTreeMap<K, Vec<S>>`, not a type that wraps it.
pub(super) trait Grouped<K, S> {
    /// `rows` added to the group of `at`, which is seeded when it was not.
    fn add(&mut self, at: K, rows: impl IntoIterator<Item = S>);

    /// The group of `at`, seeded empty when it was not: a key a reader is now told to ask for.
    fn seed(&mut self, at: K);

    /// The rows under `key`; an empty slice for a seeded key with no rows.
    ///
    /// # Errors
    /// `GroupKeyUnexpected` for a key no group was seeded with.
    fn under(&self, key: &K) -> Result<&[S], Refusal>;

    /// The groups, taken out.
    fn into_groups(self) -> std::collections::btree_map::IntoIter<K, Vec<S>>;

    /// The same keys, each row made into `made`'s value of it.
    fn map<T>(self, made: impl Fn(S) -> T) -> BTreeMap<K, Vec<T>>;
}

impl<K: Ord, S> Grouped<K, S> for BTreeMap<K, Vec<S>> {
    fn add(&mut self, at: K, rows: impl IntoIterator<Item = S>) {
        match self.get_mut(&at) {
            Some(held) => held.extend(rows),
            None => {
                let _first = self.insert(at, rows.into_iter().collect());
            }
        }
    }

    fn seed(&mut self, at: K) {
        self.add(at, []);
    }

    fn under(&self, key: &K) -> Result<&[S], Refusal> {
        self.get(key).map(Vec::as_slice).ok_or(Refusal::GroupKeyUnexpected)
    }

    fn into_groups(self) -> std::collections::btree_map::IntoIter<K, Vec<S>> {
        self.into_iter()
    }

    fn map<T>(self, made: impl Fn(S) -> T) -> BTreeMap<K, Vec<T>> {
        self.into_iter().map(|(at, rows)| (at, rows.into_iter().map(&made).collect())).collect()
    }
}

/// `rows` under the key each gives, each group in the order the rows were read, every key of `expected` seeded first.
pub(super) fn grouped_of<K: Ord, S>(expected: impl IntoIterator<Item = K>, rows: Vec<S>, key: impl Fn(&S) -> K) -> BTreeMap<K, Vec<S>> {
    let mut grouped: BTreeMap<K, Vec<S>> = expected.into_iter().map(|at| (at, Vec::new())).collect();
    for row in rows {
        grouped.add(key(&row), [row]);
    }
    grouped
}
