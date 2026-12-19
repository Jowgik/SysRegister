// expect: compiles
pub fn signed(agent: base::id::Uuid) -> engine::kind_rules::act_plan::ActPlan {
    engine::kind_rules::act_plan::ActPlan::acted(engine::kind_rules::act_plan::Acting::of("", &[]), 0).by(agent)
}
