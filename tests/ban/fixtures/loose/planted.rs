// Planted functions that return a text as their failure (ban 20), each beside a shape that must pass. Read by syn, never built.
fn plain() -> Result<(), String> {}
pub fn of_a_value() -> std::result::Result<Vec<u8>, String> {}
fn by_its_core_path() -> core::result::Result<u8, std::string::String> {}
async fn awaited() -> Result<u8, String> {}
fn a_future() -> impl Future<Output = Result<u8, String>> {}
struct Held;
impl Held {
    fn method(&self) -> Result<&str, String> {}
}
trait Asked {
    fn required(&self) -> Result<u8, String>;
}
mod inside {
    #[test]
    fn in_test_code() -> Result<(), String> {}
}
macro_rules! makes {
    ($name:ident, $made:ty) => {
        fn $name(from: $made) -> Result<$made, String> {
            nested!(fn within_a_macro_call() -> Result<(), String> {});
        }
    };
}
fn a_typed_failure() -> Result<String, Refusal> {}
fn a_text_and_no_failure() -> String {}
fn a_result_of_one_type() -> std::io::Result<String> {}
fn takes_one(read: impl Fn(&str) -> Result<u8, String>) -> Result<u8, Refusal> {}
fn returns_nothing() {}
