// expect: E0308 mismatched types
// A trigger row read from the store is a `Row`, not a `Trigger`: only `Row::checked`, which holds the stored leaf to the leaf
// of the fields, gives a trigger, so a row nobody checked cannot stand where a proven trigger is wanted.
pub fn wrong(row: trigger::Row) -> trigger::Trigger {
    row
}
