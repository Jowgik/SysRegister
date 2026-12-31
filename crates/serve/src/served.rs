//! A counted request answered by its route's handler.

use crate::front::Front;
use crate::listing::Listing;
use crate::reply::Reply;
use crate::request::Parsed;
use crate::shown_contract::contract;
use crate::{keeper, ops, telemetry};
use contract::refusal::Refusal;
use contract::wire;

impl Front {
    /// The counted request answered by its route's handler, its read or act counted in the usage table on the wall `seen` proved it on; a
    /// portal request has its proof proven first.
    pub(crate) async fn served(&self, parsed: Parsed, seen: &telemetry::Seen) -> Result<Reply, Refusal> {
        let counted = ops::counted_of(&parsed);
        let reply = match parsed {
            Parsed::Contract => Ok(Reply::ok(contract())),
            Parsed::Walls { received, environment } => {
                self.portal_proven(&received).await?;
                self.foundation(environment).await
            }
            Parsed::Founding { received, wall, founding } => {
                self.portal_proven(&received).await?;
                Box::pin(self.found(wall, *founding)).await
            }
            Parsed::Acts { wall, act } => self.act(wall, act).await,
            Parsed::Deploy { project, deploy } => self.deploy(project, deploy).await,
            Parsed::Platform => Ok(Reply::ok(self.platform.shown())),
            Parsed::Developer { received, body } => {
                self.portal_proven(&received).await?;
                self.start_developer(body.read()?.signup()?).await
            }
            Parsed::Products { received, body } => {
                self.portal_proven(&received).await?;
                Box::pin(self.add_product(wire::Product::of(body.read()?)?)).await
            }
            Parsed::ProductsOf { received, query } => {
                self.portal_proven(&received).await?;
                self.products(wire::organization(query.as_deref())?).await
            }
            Parsed::Members { product, received, body } => self.member_ordered(product, &received, &body).await,
            Parsed::Live { product, received, body } => self.live_ordered(product, &received, &body).await,
            Parsed::NewKey { product, received, body } => {
                self.portal_proven(&received).await?;
                self.new_key(product, keeper::NewKey::of(body.read()?)?).await
            }
            Parsed::KeysOf { product, received } => {
                self.portal_proven(&received).await?;
                self.keys_of(product).await
            }
            Parsed::EndKey { product, key, received, body } => self.end_key_ordered(product, key, &received, &body).await,
            Parsed::Delete { product, received, body } => self.delete_ordered(product, &received, &body).await,
            Parsed::NamedAct { wall, asked } => self.named_act(wall, asked).await,
            Parsed::NamedUnit { wall, read } => self.named_unit(wall, read).await,
            Parsed::Facts { wall, read } => self.facts(wall, read).await,
            Parsed::Replay { wall, read } => self.replay(wall, read).await,
            Parsed::Outcome { wall, read } => self.outcome(wall, read).await,
            Parsed::Kinds { wall, read } => self.kinds(wall, read).await,
            Parsed::Usage { wall, read } => self.usage(wall, read).await,
            Parsed::Heads { wall, read } => self.head(wall, read).await,
            Parsed::KindDeclaring { wall, read } => self.kind_declaring(wall, read).await,
            Parsed::UnitVersions { wall, read } => self.unit_versions(wall, read).await,
            Parsed::UnitsQueried { wall, read } => self.units_queried(wall, read).await,
            Parsed::UnitsOf { wall, read } => self.units_of(wall, read).await,
            Parsed::Place { ask } => self.place(ask).await,
            Parsed::NodeMembers { wall, read } => self.node_members(wall, read).await,
            Parsed::ActsList { wall, received, listing: Listing::Filtered(query) } => self.acts_page(wall, &received, query.as_deref()).await,
            Parsed::ActsList { wall, received, listing: Listing::Deploys } => self.deploys(wall, &received).await,
            Parsed::ActsCount { wall, received, query } => self.acts_count(wall, &received, query.as_deref()).await,
            Parsed::UnitsPage { wall, received, query } => self.units_page(wall, &received, query.as_deref()).await,
            Parsed::UnitsCount { wall, received, query } => self.units_count(wall, &received, query.as_deref()).await,
            Parsed::WebhooksList { wall, received } => self.webhooks_list(wall, &received).await,
            Parsed::WebhookAdd { wall, received, body } => self.webhook_add(wall, &received, &body).await,
            Parsed::WebhookEnable { wall, endpoint, received, body } => self.webhook_enable(wall, endpoint, &received, &body).await,
            Parsed::ReadinessList { wall, received } => self.readiness_list(wall, &received).await,
            Parsed::ReadinessAdd { wall, received, body } => self.readiness_add(wall, &received, &body).await,
            Parsed::ExportAdd { wall, received, body } => self.export_add(wall, &received, &body).await,
            Parsed::ExportDump { wall, received, through, format } => self.export_dump(wall, &received, through, &format).await,
            Parsed::VerifyAdd { wall, received, body } => self.verify_add(wall, &received, &body).await,
            Parsed::Telemetry { wall, received } => self.telemetry_of(wall, &received).await,
            Parsed::FrontTelemetry { received } => self.telemetry_all(&received).await,
            Parsed::Invited { organization, received, body } => self.invited_ordered(organization, &received, &body).await,
            Parsed::Rename { product, received, body } => self.rename_ordered(product, &received, &body).await,
            Parsed::Stop { product, received, body } => self.stop_ordered(product, &received, &body).await,
            Parsed::Restore { product, received, body } => self.restore_ordered(product, &received, &body).await,
            Parsed::AdminStop { product, received, body } => self.admin_stop_ordered(product, &received, &body).await,
            Parsed::AdminRestore { product, received, body } => self.admin_restore_ordered(product, &received, &body).await,
            Parsed::AdminDelete { product, received, body } => self.admin_delete_ordered(product, &received, &body).await,
            Parsed::AdminRollback { product, received, body } => self.admin_rollback_ordered(product, &received, &body).await,
            Parsed::RemoveMember { product, member, received, body } => self.removal_ordered(product, member, &received, &body).await,
            Parsed::AgentKeys { wall, received, agent } => self.agent_keys(wall, &received, agent).await,
            Parsed::UnitNodes { wall, unit, received, query } => self.unit_nodes(wall, unit, &received, query.as_deref()).await,
            Parsed::Grants { wall, received, query } => self.grants_page(wall, &received, query.as_deref()).await,
            Parsed::KindVersions { wall, kind, received, query } => self.kind_versions(wall, &kind, &received, query.as_deref()).await,
            Parsed::Statement { wall, unit, received, query } => self.statement(wall, unit, &received, query.as_deref()).await,
            Parsed::AsOf { wall, unit, received, query } => self.as_of(wall, unit, &received, query.as_deref()).await,
            Parsed::Dated { wall, unit, received, query } => self.dated(wall, unit, &received, query.as_deref()).await,
            Parsed::Graph { wall, received, body } => self.graph(wall, &received, &body).await,
            Parsed::Operations { received, query } => {
                self.portal_proven(&received).await?;
                self.operations(query.as_deref()).await
            }
            Parsed::TokenKeyAdd { wall, received, body } => self.token_key_add(wall, &received, &body).await,
            Parsed::TokenKeys { wall, received } => self.token_keys(wall, &received).await,
            Parsed::TokenKeySettings { wall, publishable, received, body } => self.token_key_settings(wall, publishable, &received, &body).await,
            Parsed::SignIn { wall, ask } => self.sign_in(wall, &ask).await,
            Parsed::Effect { wall, action, received, body } => self.effect(wall, action, &received, &body).await,
        }?;
        self.counted_usage(seen, counted).await;
        Ok(reply)
    }
}
