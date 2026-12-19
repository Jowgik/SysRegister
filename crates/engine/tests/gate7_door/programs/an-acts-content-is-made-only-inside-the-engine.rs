// expect: E0624 private
// An act's content, which the writer's plan is built from, is made only by the engine from a command: no caller makes one by hand.
pub fn made() -> engine::command::Content {
    engine::command::Content::new(String::from("pays a purse"), Vec::new())
}
