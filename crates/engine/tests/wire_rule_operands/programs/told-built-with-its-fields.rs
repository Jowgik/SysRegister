// expect: E0451 fields `stated`, `earlier` and `balances` of struct `engine::kind_rules::act_plan::Told` are private
pub fn build() -> engine::kind_rules::act_plan::Told {
    engine::kind_rules::act_plan::Told { stated: std::collections::BTreeSet::new(), earlier: Vec::new(), balances: Vec::new() }
}
