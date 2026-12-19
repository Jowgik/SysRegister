// expect: E0624 method `legs` is private
// design.md section 6, step 6: the zero-sum is judged in one place; `legs` is private to the judge, so no other path of the engine
// sums the legs of an act on its own.
pub fn wrong(kinds: &engine::kind_rules::kinds::WallKinds, plan: &engine::kind_rules::act_plan::ActPlan) {
    let _sum = kinds.legs(plan);
}
