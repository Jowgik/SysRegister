// expect: E0061 takes 3 arguments but 1 argument was supplied
// The one way to a trigger is to prove a claim at a time, the system's, with the facts it states: proving it without them is
// not a program.
pub fn wrong(received: trigger::claim::Received, keys: &trigger::key::KeySet) -> usize {
    let _proven = received.verify(keys);
    0
}
