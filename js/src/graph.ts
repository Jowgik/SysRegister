// The graph read (ADR 0019; `POST /v1/walls/{wall}/graph`): one query tree over a wall's units, nodes, members, versions and facts, read
// at one head. The contract shows the tree and its answer in words, as a tree of hops has no flat list of fields, so their types are written
// here from the types the front parses and answers (crates/contract/src/graph/parsing.rs, answer.rs). A version, a fact and a unit at a time
// are the ones answers.ts reads, made from the contract. A query is sent as it is written.

import { idOf, wordOf } from "./answer_reads.js";
import { UnitAt, unitAtOf, UnitVersion, unitVersionOf, VersionFact, versionFactOf } from "./answers.js";
import type { Id } from "./id.js";
import type { Fields } from "./json.js";

/** A hop under a unit: the nodes of a membership kind it stands in, a page of its versions, or the unit as it stood at `at`, in
 * microseconds. `limit` is how many rows the page holds, 1 to 200, and `after` the `next` an earlier answer gave. */
export type GraphUnitHop =
  | { readonly hop: "nodes"; readonly kind: string; readonly limit: number; readonly after?: Id; readonly hops: readonly GraphNodeHop[] }
  | { readonly hop: "versions"; readonly limit: number; readonly after?: number }
  | { readonly hop: "asOf"; readonly at: number };

/** A hop under a node: the units of a kind that are its members, or the nodes of a membership kind nested in it. */
export type GraphNodeHop =
  | { readonly hop: "members"; readonly kind: string; readonly limit: number; readonly after?: Id; readonly facts: readonly Id[]; readonly hops: readonly GraphUnitHop[] }
  | { readonly hop: "inner"; readonly kind: string; readonly limit: number; readonly after?: Id; readonly hops: readonly GraphNodeHop[] };

/** The query tree, from what it starts at: one unit, a page of a kind's units, or one node. A fact is named by its attribute's id. The
 * front refuses a tree of more than 8 hops on a path, 200 rows a hop or 2,000 rows in all with JG1636. */
export type GraphQuery =
  | { readonly by: "unit"; readonly unit: Id; readonly kind: string; readonly facts: readonly Id[]; readonly hops: readonly GraphUnitHop[] }
  | { readonly by: "kind"; readonly kind: string; readonly limit: number; readonly after?: Id; readonly facts: readonly Id[]; readonly hops: readonly GraphUnitHop[] }
  | { readonly by: "node"; readonly node: Id; readonly kind: string; readonly hops: readonly GraphNodeHop[] };

/** A unit at its place in the tree, with the facts asked that the read grant opens and each hop's answer in the order asked. */
export interface GraphUnit {
  readonly unit: Id;
  readonly kind: string;
  /** the version of that kind the unit is pinned to */
  readonly kindVersion: number;
  readonly facts: readonly VersionFact[];
  readonly hops: readonly GraphUnitRead[];
}

/** A node at its place in the tree. */
export interface GraphNode {
  readonly node: Id;
  readonly kind: string;
  /** the version of that kind the node is pinned to */
  readonly kindVersion: number;
  readonly hops: readonly GraphNodeRead[];
}

/** What a hop under a unit read. `next` is the cursor of the next page, null when no row is left. */
export type GraphUnitRead =
  | { readonly hop: "nodes"; readonly nodes: readonly GraphNode[]; readonly next: Id | null }
  | { readonly hop: "versions"; readonly versions: readonly UnitVersion[]; readonly next: number | null }
  | { readonly hop: "asOf"; readonly stood: UnitAt };

/** What a hop under a node read. */
export type GraphNodeRead =
  | { readonly hop: "members"; readonly members: readonly GraphUnit[]; readonly next: Id | null }
  | { readonly hop: "inner"; readonly nodes: readonly GraphNode[]; readonly next: Id | null };

/** What the root read, by what the tree starts at. */
export type GraphRoot =
  | { readonly by: "unit"; readonly unit: GraphUnit }
  | { readonly by: "kind"; readonly units: readonly GraphUnit[]; readonly next: Id | null }
  | { readonly by: "node"; readonly node: GraphNode };

/** The answer of a graph read, in the shape of its query. */
export interface GraphAnswer {
  readonly root: GraphRoot;
  /** the most rows the tree could answer */
  readonly mostRows: number;
}

function unitReadOf(fields: Fields): GraphUnitRead {
  const hop = wordOf(fields, "hop", ["nodes", "versions", "asOf"]);
  switch (hop) {
    case "nodes":
      return { hop, nodes: fields.list("nodes").map(graphNodeOf), next: fields.nullable("next", idOf) };
    case "versions":
      return { hop, versions: fields.list("versions").map(unitVersionOf), next: fields.nullable("next", (held, name) => held.number(name)) };
    case "asOf":
      return { hop, stood: unitAtOf(fields.object("stood")) };
  }
}

function nodeReadOf(fields: Fields): GraphNodeRead {
  const hop = wordOf(fields, "hop", ["members", "inner"]);
  switch (hop) {
    case "members":
      return { hop, members: fields.list("members").map(graphUnitOf), next: fields.nullable("next", idOf) };
    case "inner":
      return { hop, nodes: fields.list("nodes").map(graphNodeOf), next: fields.nullable("next", idOf) };
  }
}

function graphUnitOf(fields: Fields): GraphUnit {
  return {
    unit: idOf(fields, "unit"),
    kind: fields.text("kind"),
    kindVersion: fields.number("kind_version"),
    facts: fields.list("facts").map(versionFactOf),
    hops: fields.list("hops").map(unitReadOf),
  };
}

function graphNodeOf(fields: Fields): GraphNode {
  return { node: idOf(fields, "node"), kind: fields.text("kind"), kindVersion: fields.number("kind_version"), hops: fields.list("hops").map(nodeReadOf) };
}

function graphRootOf(fields: Fields): GraphRoot {
  const by = wordOf(fields, "by", ["unit", "kind", "node"]);
  switch (by) {
    case "unit":
      return { by, unit: graphUnitOf(fields.object("unit")) };
    case "kind":
      return { by, units: fields.list("units").map(graphUnitOf), next: fields.nullable("next", idOf) };
    case "node":
      return { by, node: graphNodeOf(fields.object("node")) };
  }
}

/** The answer of `POST /v1/walls/{wall}/graph`; a place of another shape is a `WireError` naming it. */
export function graphAnswerOf(fields: Fields): GraphAnswer {
  return { root: graphRootOf(fields.object("root")), mostRows: fields.number("most_rows") };
}
