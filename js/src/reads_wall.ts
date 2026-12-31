// The signed reads of a wall that count, list and date its record (docs/contract.json; crates/serve/src/parse/mod.rs): one method per
// route, its path from the route table, its proof and its sending the client's own (`Front`), its answer read by the reader made from the
// contract (answers.ts). A time is the front's UTC second, `YYYY-MM-DDTHH:MM:SSZ`; the front refuses another form with its own code.

import {
  ActCounts,
  actCountsOf,
  AgentKeyList,
  agentKeyListOf,
  DeployList,
  deployListOf,
  ExportDump,
  exportDumpOf,
  GrantList,
  grantListOf,
  KindVersions,
  kindVersionsOf,
  Statement,
  statementOf,
  Telemetry,
  telemetryOf,
  UnitAt,
  unitAtOf,
  UnitCounts,
  unitCountsOf,
  UnitDated,
  unitDatedOf,
  UnitNodes,
  unitNodesOf,
  Usage,
  usageOf,
} from "./answers.js";
import type { Signer } from "./claim.js";
import type { Id } from "./id.js";
import type { Fields } from "./json.js";
import { filterQuery } from "./ops.js";
import { Asked, OperationsRoute, readHash, Route, routes } from "./wire.js";

/** The kind a count of units is narrowed to; every kind when left out. */
export interface UnitCountsFilter {
  readonly kind?: string;
}

/** The window a count of acts is over, both seconds held. */
export interface ActsWindow {
  readonly from: string;
  readonly to: string;
}

/** The dump's format: 1, or left out, the dump to plain Postgres; 2, the dump and the wall's signed history through the same act. */
export interface DumpFormat {
  readonly format?: 1 | 2;
}

/** One page of a list: how many entries it holds, 1 to 100 (100 when left out), and the `next` the page before gave. */
export interface PageFilter {
  readonly limit?: number;
  readonly after?: string;
}

/** The measure and the period of a unit's statement, both ends held. */
export interface StatementPeriod {
  readonly measure: Id;
  readonly from: string;
  readonly to: string;
}

/** The names of each read's query pairs, as the contract names them, in the order the SDK writes them. */
export const WALL_READ_FILTERS = {
  unitCounts: ["kind"],
  actCounts: ["from", "to"],
  exportDump: ["format"],
  unitNodes: ["limit", "after"],
  grants: ["limit", "after"],
  kindVersions: ["limit", "after"],
  statement: ["measure", "from", "to"],
  asOf: ["at"],
  dated: ["date"],
} as const satisfies { [name in OperationsRoute]?: readonly string[] };

/** The reads of a wall, sent by the client that extends it: the client owns the path, the proof and the request. */
export abstract class WallReads {
  /** The path of `route` on a wall, with the ids it names filled in. */
  protected abstract wallPath(route: Route, ids: { readonly [name: string]: string }): string;

  /** A GET of `target` proven by `signer` over `hash`. */
  protected abstract wallGet(route: Route, target: string, signer: Signer, hash: Uint8Array): Promise<Fields>;

  /** A GET of `target` proven by `signer` over the request itself (`operationHash`). */
  protected abstract wallOperation(name: OperationsRoute, target: string, signer: Signer): Promise<Fields>;

  /** The read `name` of `signer`'s wall, with the path's other `ids` and the query's text. */
  #read(name: OperationsRoute, signer: Signer, ids: { readonly [name: string]: string }, query: string | null): Promise<Fields> {
    const path = this.wallPath(routes[name], { wall: signer.place.organization, ...ids });
    return this.wallOperation(name, query === null ? path : `${path}?${query}`, signer);
  }

  /** `GET /v1/walls/{wall}/units/count`: how many units of each kind the read grant reaches, of one kind when `filter` names it (`{}` for every kind). */
  async unitCounts(signer: Signer, filter: UnitCountsFilter): Promise<UnitCounts> {
    return unitCountsOf(await this.#read("unitCounts", signer, {}, filterQuery(WALL_READ_FILTERS.unitCounts, filter)));
  }

  /** `GET /v1/walls/{wall}/usage`: the wall's usage meters, by a read `signer` signs over the wall. */
  async usage(signer: Signer): Promise<Usage> {
    const wall = signer.place.organization;
    return usageOf(await this.wallGet(routes.usage, this.wallPath(routes.usage, { wall }), signer, readHash(Asked.Usage, wall)));
  }

  /** `GET /v1/walls/{wall}/acts/count`: how many acts of the window were accepted and refused, the refused by code. */
  async actCounts(signer: Signer, window: ActsWindow): Promise<ActCounts> {
    return actCountsOf(await this.#read("actCounts", signer, {}, filterQuery(WALL_READ_FILTERS.actCounts, window)));
  }

  /** `GET /v1/walls/{wall}/exports/{through}`: the wall's dump through the act at `through` of its sequence, in the format asked (`{}` for plain Postgres). */
  async exportDump(signer: Signer, through: bigint, format: DumpFormat): Promise<ExportDump> {
    return exportDumpOf(await this.#read("exportDump", signer, { through: through.toString() }, filterQuery(WALL_READ_FILTERS.exportDump, format)));
  }

  /** `GET /v1/walls/{wall}/deploys`: the wall's deploy history, each act that declared, moved or ended a kind. */
  async deploys(signer: Signer): Promise<DeployList> {
    return deployListOf(await this.#read("deploys", signer, {}, null));
  }

  /** `GET /v1/walls/{wall}/telemetry`: the wall's requests as the front counted them. */
  async telemetry(signer: Signer): Promise<Telemetry> {
    return telemetryOf(await this.#read("telemetry", signer, {}, null));
  }

  /** `GET /v1/walls/{wall}/agents/{agent}/keys`: the keys of an agent and the grants it was given. */
  async agentKeys(signer: Signer, agent: Id): Promise<AgentKeyList> {
    return agentKeyListOf(await this.#read("agentKeys", signer, { agent }, null));
  }

  /** `GET /v1/walls/{wall}/units/{unit}/nodes`: one page of the nodes a unit has joined or left (`{}` for the first). */
  async unitNodes(signer: Signer, unit: Id, page: PageFilter): Promise<UnitNodes> {
    return unitNodesOf(await this.#read("unitNodes", signer, { unit }, filterQuery(WALL_READ_FILTERS.unitNodes, page)));
  }

  /** `GET /v1/walls/{wall}/grants`: one page of the wall's grants with the clauses that limit each (`{}` for the first). */
  async grants(signer: Signer, page: PageFilter): Promise<GrantList> {
    return grantListOf(await this.#read("grants", signer, {}, filterQuery(WALL_READ_FILTERS.grants, page)));
  }

  /** `GET /v1/walls/{wall}/kinds/{kind}/versions`: one page of a kind's versions, with the kinds in force that name it (`{}` for the first). */
  async kindVersions(signer: Signer, kind: string, page: PageFilter): Promise<KindVersions> {
    return kindVersionsOf(await this.#read("kindVersions", signer, { kind: encodeURIComponent(kind) }, filterQuery(WALL_READ_FILTERS.kindVersions, page)));
  }

  /** `GET /v1/walls/{wall}/units/{unit}/statement`: the unit's lines in a measure over a period, each with the balance after it. */
  async statement(signer: Signer, unit: Id, period: StatementPeriod): Promise<Statement> {
    return statementOf(await this.#read("statement", signer, { unit }, filterQuery(WALL_READ_FILTERS.statement, period)));
  }

  /** `GET /v1/walls/{wall}/units/{unit}/as-of`: the unit as it stood at the system time `at`. */
  async asOf(signer: Signer, unit: Id, at: string): Promise<UnitAt> {
    return unitAtOf(await this.#read("asOf", signer, { unit }, filterQuery(WALL_READ_FILTERS.asOf, { at })));
  }

  /** `GET /v1/walls/{wall}/units/{unit}/dated`: the unit as it stood at the business date `date`, with the proof of its version. */
  async dated(signer: Signer, unit: Id, date: string): Promise<UnitDated> {
    return unitDatedOf(await this.#read("dated", signer, { unit }, filterQuery(WALL_READ_FILTERS.dated, { date })));
  }
}
