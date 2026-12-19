// expect: E0451 private
// founder, 2026-11-20: "FIX PROPERLY". A value leg is made only by `Declared::between`, which refuses a kind version that declares no such
// measure (JG1236). Its fields are private, so no program writes a leg with a measure its kinds do not declare.
pub fn wrong(measure: base::id::Uuid, from: base::id::Uuid, to: base::id::Uuid) -> engine::kind_rules::judge::Declared {
    engine::kind_rules::judge::Declared { measure, from, to }
}
