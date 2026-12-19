// expect: E0451 fields `reason`, `effects`, `signed` and `told` of struct `Acting` are private
pub fn build() -> engine::kind_rules::act_plan::Acting {
    engine::kind_rules::act_plan::Acting { reason: String::new(), effects: Vec::new(), signed: engine::kind_rules::act_plan::Signed::Nobody, told: std::collections::BTreeMap::new() }
}
