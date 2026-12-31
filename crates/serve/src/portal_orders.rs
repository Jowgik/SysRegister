//! The orders on a product or an organization the portal signs: its proof proven, then the body read, then the order done.

use crate::front::Front;
use crate::platform;
use crate::reply::Reply;
use crate::route::{Sent, body};
use base::id::Uuid;
use contract::refusal::Refusal;
use contract::wire;
use trigger::claim::Received;

impl Front {
    /// The addition of a member to `product`, ordered.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `add_member`.
    pub(crate) async fn member_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::Members>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        Box::pin(self.add_member(product, wire::Member::of(&body.read()?)?)).await
    }

    /// The live wall of `product`, ordered.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `add_live`.
    pub(crate) async fn live_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::Live>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        Box::pin(self.add_live(product, wire::Live::of(body.read()?)?)).await
    }

    /// The delete of `product`, ordered.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `delete_product`.
    pub(crate) async fn delete_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::Delete>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.delete_product(product, platform::Orderer::Owner(body.read()?.ordered_by()?)).await
    }

    /// The delete of `product`, ordered by an administrator.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `delete_product`.
    pub(crate) async fn admin_delete_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::AdminDelete>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.delete_product(product, body.read()?.orderer(received.claim().agent())?).await
    }

    /// The definitions rollback of `product`, ordered by an administrator.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `rollback_definitions`.
    pub(crate) async fn admin_rollback_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::AdminRollback>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        let orderer = body.read()?.orderer(received.claim().agent())?;
        self.rollback_definitions(product, &orderer).await
    }

    /// The end of the key `key` of `product`, ordered.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `end_key`.
    pub(crate) async fn end_key_ordered(&self, product: Uuid, key: Uuid, received: &Received, body: &Sent<body::EndKey>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.end_key(product, key, body.read()?.ordered_by()?).await
    }

    /// The start of an invited developer in `organization`, ordered.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `start_invited`.
    pub(crate) async fn invited_ordered(&self, organization: Uuid, received: &Received, body: &Sent<body::Invited>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.start_invited(organization, platform::Invitation::of(body.read()?)?).await
    }

    /// The new name of `product`, ordered.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `rename_product`.
    pub(crate) async fn rename_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::Rename>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        let (developer, name) = body.read()?.order()?;
        self.rename_product(product, developer, name).await
    }

    /// The stop of `product`, ordered by its owner.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `stop_product`.
    pub(crate) async fn stop_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::Stop>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.stop_product(product, platform::Orderer::Owner(body.read()?.ordered_by()?)).await
    }

    /// The restore of `product`, ordered by its owner.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `restore_product`.
    pub(crate) async fn restore_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::Restore>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.restore_product(product, platform::Orderer::Owner(body.read()?.ordered_by()?)).await
    }

    /// The stop of `product`, ordered by an administrator.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `stop_product`.
    pub(crate) async fn admin_stop_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::AdminStop>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.stop_product(product, body.read()?.orderer(received.claim().agent())?).await
    }

    /// The restore of `product`, ordered by an administrator.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `restore_product`.
    pub(crate) async fn admin_restore_ordered(&self, product: Uuid, received: &Received, body: &Sent<body::AdminRestore>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.restore_product(product, body.read()?.orderer(received.claim().agent())?).await
    }

    /// The removal of `member` from `product`, ordered.
    ///
    /// # Errors
    /// The proof's refusal; the body's; as `remove_member`.
    pub(crate) async fn removal_ordered(&self, product: Uuid, member: Uuid, received: &Received, body: &Sent<body::RemoveMember>) -> Result<Reply, Refusal> {
        self.portal_proven(received).await?;
        self.remove_member(product, member, body.read()?.ordered_by()?).await
    }
}
