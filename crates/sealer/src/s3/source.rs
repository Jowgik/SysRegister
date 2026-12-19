//! The store as a source of heads.

use super::heads::S3Heads;
use super::held::Held;
use base::id::Uuid;
use seal::head::{Anchored, HeadSource, Latest};
use seal::refusal::Refusal;
use std::future::Future;
use std::pin::Pin;

impl HeadSource for S3Heads {
    fn latest(&self, wall: Uuid) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        Box::pin(async move {
            match self.latest_number(wall).await? {
                Latest::Nothing => Ok(Anchored::Nothing),
                Latest::At(number) => match self.at(wall, number).await? {
                    Held::Present(head) => Ok(Anchored::Latest(head)),
                    // The key is listed and holds no version: only a delete marker is left of the latest head.
                    Held::Absent => Err(Refusal::PublishHeadGone),
                },
            }
        })
    }

    fn at(&self, wall: Uuid, number: i64) -> Pin<Box<dyn Future<Output = Result<Anchored, Refusal>> + Send + '_>> {
        Box::pin(async move {
            // The store's own read of a number, `S3Heads::at`: the one path to a head by its number, which the writer settles against too.
            match S3Heads::at(self, wall, number).await? {
                Held::Present(head) => Ok(Anchored::Latest(head)),
                Held::Absent => Ok(Anchored::Nothing),
            }
        })
    }
}
