// expect: E0451 private
pub fn build(_id: base::id::Uuid) -> operators::rule::Context<'static> {
    operators::rule::Context { unit: loop {}, member: loop {}, node: loop {}, act_time: loop {}, acts: loop {}, holdings: loop {} }
}
