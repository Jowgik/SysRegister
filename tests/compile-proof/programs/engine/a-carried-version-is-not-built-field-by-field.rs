// expect: E0451 private
// founder, 2026-11-20: "FIX PROPERLY"; founder-rulings.md#identity-agent-permission: "no runtime. all must be typed." A `Carried` is a kind
// version whose every named attribute a declaration stands for (JG056). Its fields are private, so no program writes one with the version of
// its choosing; it is made only by `Carried::declared`, `Carried::moved` and `Carried::read`, the declarations doors.
pub fn wrong(
    carried: engine::kind_rules::carried::Carried,
    project: base::id::Uuid,
    held: engine::kind_rules::kinds::Held,
) -> engine::kind_rules::carried::Carried {
    engine::kind_rules::carried::Carried { project, held, ..carried }
}
