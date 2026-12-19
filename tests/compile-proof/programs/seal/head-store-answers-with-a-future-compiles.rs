// expect: compiles
// Beside the wrong program: a head store answers with a future the engine awaits.
#[derive(Debug)]
pub struct Awaited;

impl seal::head::HeadSource for Awaited {
    fn latest(&self, _wall: base::id::Uuid) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<seal::head::Anchored, seal::refusal::Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(Err(seal::refusal::Refusal::PublishUnreachable)))
    }

    fn at(&self, _wall: base::id::Uuid, _number: i64) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<seal::head::Anchored, seal::refusal::Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(Err(seal::refusal::Refusal::PublishUnreachable)))
    }
}
