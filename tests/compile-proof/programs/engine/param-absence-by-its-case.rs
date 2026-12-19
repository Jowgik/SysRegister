// expect: compiles
// Beside the wrong program: an absence is stated as its own case, naming the column kind it stands for.
pub fn right() -> engine::bind::Param {
    engine::bind::Param::Absent(engine::bind::Carrying::Flag)
}
