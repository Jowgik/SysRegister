//! The walk of a declared tree through the engine's hops at one head.

use crate::grant::Reader;
use base::id::Uuid;
use base::mark::Read as Marked;
use contract::answer::VersionsAnswer;
use contract::customer::AsOfAnswer;
use contract::graph::{NodeAnswer, NodeHop, NodeHopAnswer, Rooted, Tree, UnitAnswer, UnitBranch, UnitHop, UnitHopAnswer};
use contract::refusal::Refusal;
use engine::grant::ReadScope;
use engine::opening::{Reader as Shown, Revealed, SealedRow};
use engine::read::graph::Head;
use engine::writer::Writer;
use node::member::Member;
use record::fact::FactRow;
use record::start::Start;
use record::state::VersionRow;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;

/// What one walk reads by: the proven reader, whose read grant every hop is held to; the wall's writer; the facts' names; and how
/// sensitive values are shown to this reader (opened to the service role, sealed to every other).
#[derive(Debug)]
pub struct Walk<'a> {
    pub(super) reader: &'a Reader,
    pub(super) writer: &'a Writer,
    pub(super) labels: &'a BTreeMap<Uuid, String>,
    pub(super) shown: &'a Shown,
}

/// The id of the unit a member is, when it is a unit; none for a member of another atom.
const fn record_of(member: &Member) -> Option<Uuid> {
    match *member {
        Member::Record(unit) => Some(unit),
        Member::Trigger(_) | Member::Action(_) | Member::Transaction(_) | Member::Node(_) => None,
    }
}

/// The id of the node a member is, when it is a node; none for a member of another atom.
const fn node_of(member: &Member) -> Option<Uuid> {
    match *member {
        Member::Node(node) => Some(node),
        Member::Record(_) | Member::Trigger(_) | Member::Action(_) | Member::Transaction(_) => None,
    }
}

impl Walk<'_> {
    /// The root of the tree.
    pub(super) async fn root(&self, head: &mut Head, tree: &Tree) -> Result<Rooted, Refusal> {
        match tree {
            Tree::Unit { unit, kind, branch } => {
                let read = head.unit(*unit).await?;
                if read.is_empty() {
                    return Err(Refusal::UnitUnknown);
                }
                let scope = self.reader.scope(read.listed()).await?;
                let start = read.within(&scope).into_iter().next().ok_or(Refusal::Node(node::refusal::Refusal::NotGranted))?;
                if start.under().name() != kind {
                    return Err(Refusal::UnitUnknown);
                }
                Ok(Rooted::Unit { unit: self.unit(head, &scope, &start, branch).await? })
            }
            Tree::Kind { kind, page, branch } => {
                let read = head.units_of(kind).await?;
                let scope = self.reader.scope(read.listed()).await?;
                let cut = page.cut(read.within(&scope), Start::unit);
                let mut units = Vec::with_capacity(cut.rows().len());
                for start in cut.rows() {
                    units.push(self.unit(head, &scope, start, branch).await?);
                }
                Ok(Rooted::Kind { units, next: cut.next().map(ToString::to_string) })
            }
            Tree::Node { node, kind, branch } => {
                let header = head.node(*node).await?.ok_or(Refusal::NodeUnknown)?;
                if header.under().name() != kind {
                    return Err(Refusal::NodeUnknown);
                }
                Ok(Rooted::Node { node: self.node(head, &header, branch).await? })
            }
        }
    }

    /// One unit `start` started, which `scope` reached, and what `branch` reads of it.
    fn unit<'s>(&'s self, head: &'s mut Head, scope: &'s ReadScope, start: &'s Start<Marked>, branch: &'s UnitBranch) -> Pin<Box<dyn Future<Output = Result<UnitAnswer, Refusal>> + Send + 's>> {
        Box::pin(async move {
            let unit = start.unit();
            let facts = head.facts_of(scope, unit, branch.facts()).await?;
            let mut hops = Vec::with_capacity(branch.hops().len());
            for hop in branch.hops() {
                hops.push(match hop {
                    UnitHop::Nodes { kind, page, branch: below } => {
                        let headers: Vec<node::Header<Marked>> = head.nodes_of(scope, unit).await?.into_iter().filter(|header| header.under().name() == kind).collect();
                        let cut = page.cut(headers, node::Header::id);
                        let mut nodes = Vec::with_capacity(cut.rows().len());
                        for header in cut.rows() {
                            nodes.push(self.node(head, header, below).await?);
                        }
                        UnitHopAnswer::Nodes { nodes, next: cut.next().map(ToString::to_string) }
                    }
                    UnitHop::Versions { page } => {
                        let whole = head.versions_of(scope, unit).await?;
                        let (versions, stated) = whole.into_parts();
                        let cut = page.cut(versions, VersionRow::version);
                        let kept: BTreeSet<Uuid> = cut.rows().iter().map(VersionRow::tx).collect();
                        let facts: Vec<FactRow<Marked>> = stated.into_iter().filter(|row| kept.contains(&row.tx())).collect();
                        let revealed = match self.shown {
                            Shown::Service(role) => self.writer.reveal(role, unit, facts.iter().map(SealedRow::of).collect()).await?,
                            Shown::Ungranted => Revealed::nothing(self.writer.wall()),
                        };
                        let answer = VersionsAnswer::opened(start, cut.rows(), &facts, self.labels, &revealed)?;
                        UnitHopAnswer::Versions { versions: answer.versions, next: cut.next().copied() }
                    }
                    UnitHop::AsOf { at } => {
                        let stood = head.as_of(scope, unit, *at).await?;
                        UnitHopAnswer::AsOf { stood: AsOfAnswer::of(unit, *at, &stood, self.labels)? }
                    }
                });
            }
            Ok(UnitAnswer::of(start, &facts, self.labels, hops))
        })
    }

    /// One node and what `branch` reads of it: its members and inner nodes, each held to the reader's read grant.
    fn node<'s>(&'s self, head: &'s mut Head, header: &'s node::Header<Marked>, branch: &'s [NodeHop]) -> Pin<Box<dyn Future<Output = Result<NodeAnswer, Refusal>> + Send + 's>> {
        Box::pin(async move {
            let mut hops = Vec::with_capacity(branch.len());
            for hop in branch {
                let read = head.members_of(header.id()).await?;
                let scope = self.reader.scope(read.listed()).await?;
                let reached: Vec<Member> = read.within(&scope).iter().map(node::change::Change::member).collect();
                hops.push(match hop {
                    NodeHop::Members { kind, page, branch: below } => {
                        let units: Vec<Uuid> = reached.iter().filter_map(record_of).collect();
                        let starts: Vec<Start<Marked>> = head.starts_among(&units).await?.into_iter().filter(|start| start.under().name() == kind).collect();
                        let cut = page.cut(starts, Start::unit);
                        let mut members = Vec::with_capacity(cut.rows().len());
                        for start in cut.rows() {
                            members.push(self.unit(head, &scope, start, below).await?);
                        }
                        NodeHopAnswer::Members { members, next: cut.next().map(ToString::to_string) }
                    }
                    NodeHop::Inner { kind, page, branch: below } => {
                        let nodes: Vec<Uuid> = reached.iter().filter_map(node_of).collect();
                        let headers: Vec<node::Header<Marked>> = head.headers_among(&nodes).await?.into_iter().filter(|inner| inner.under().name() == kind).collect();
                        let cut = page.cut(headers, node::Header::id);
                        let mut inner = Vec::with_capacity(cut.rows().len());
                        for nested in cut.rows() {
                            inner.push(self.node(head, nested, below).await?);
                        }
                        NodeHopAnswer::Inner { nodes: inner, next: cut.next().map(ToString::to_string) }
                    }
                });
            }
            Ok(NodeAnswer::of(header, hops))
        })
    }
}
