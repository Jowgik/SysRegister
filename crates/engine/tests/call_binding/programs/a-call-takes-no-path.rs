// expect: E0599 no method named `moving` found
// A call has no way to move value: the paths of a call are the expansion's.
pub fn wrong(call: engine::grant::Call, path: record::path::Move) {
    let _called = call.moving(path);
}
