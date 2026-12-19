// expect: E0053 method `latest` has an incompatible type for trait
// Async/await (docs/design/rust-properties.md): a head store is reached over the network, so its read is a future the engine
// awaits (`HeadSource::latest -> Latest`); a store that answers in place, holding the engine's thread while it waits, is not a
// head store.
#[derive(Debug)]
pub struct InPlace;

impl seal::head::HeadSource for InPlace {
    fn latest(&self, _wall: base::id::Uuid) -> Result<seal::head::Anchored, seal::refusal::Refusal> {
        Err(seal::refusal::Refusal::PublishUnreachable)
    }

    fn at(&self, _wall: base::id::Uuid, _number: i64) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<seal::head::Anchored, seal::refusal::Refusal>> + Send + '_>> {
        Box::pin(std::future::ready(Err(seal::refusal::Refusal::PublishUnreachable)))
    }
}
