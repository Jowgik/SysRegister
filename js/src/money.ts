// Money by currency name (crates/front/src/transaction_def.rs, deploy.rs, byname.rs; ADR 0004, ADR 0005 section 5; design.md section 5): an app moves value
// between accounts, each amount in a currency, and reads what an account holds.
//
//   const bank = ledger({ url, secretKey });
//   await bank.transfer([{ currency: "KRW", amount: 1000, from: source, to: alice }]);
//   await bank.transfer([
//     { currency: "KRW", amount: 300, from: alice, to: bob },
//     { currency: "USD", amount: 50, from: source, to: bob },
//   ]);
//   const won = await bank.balance(alice, "KRW");
//
// A currency is a measure: an account kind of the definitions file writes `"value": {"owe": false, "hold": true, "measures": ["KRW"]}`, and the
// deploy declares each measure in the wall. A move lowers one account and raises another by one amount in one currency, so every currency
// balances by construction (design.md section 5) and no balance is checked here; every refusal is the engine's, with the engine's code
// (`SregRefusal`): JG312 and JG313 for a holding past what its kind's sides allow, JG1212 for a currency the account's kind does not declare,
// JG1236 for an account whose kind declares no value, JG068 for a measure the wall does not declare. Several moves in one act are applied whole or refused whole. The SDK states no rate, rounds nothing and exchanges nothing (design-gates.md,
// gate 2): the caller states every amount.

import { Holding, holdingOf } from "./answers.js";
import { answerHeld, fetchWithWake, Applied, Front, refusalOf } from "./client.js";
import { Signer } from "./claim.js";
import { Content, emptyContent, signCommand, Transfer } from "./command.js";
import type { NamedReadRequest } from "./bodies.js";
import { lookedHash } from "./developer.js";
import { Held } from "./exactjson.js";
import { exactWhole, NUMBER_NOT_EXACT } from "./exactshape.js";
import { HEADER, JSON_MEDIA, STATUS } from "./http.js";
import { Id, issueId } from "./id.js";
import { SregOptions, Why } from "./jowgik.js";
import { Fields } from "./json.js";
import { I64_LEAST, I64_MOST } from "./limits.js";
import { measureOf } from "./measures.js";
import { EnvironmentWallNotFounded, KeyPlace } from "./place.js";
import { SecretKey } from "./secretkey.js";
import { pathOf, proofBody, routes } from "./wire.js";

export { isMeasureName, measureOf, MeasureNameMalformed } from "./measures.js";

/** One move of value: an amount in a currency from one account to another. */
export interface Move {
  /** The currency, written as the definitions file writes it: `KRW`, `USD`. */
  readonly currency: string;
  /** Whole minor units (won, cents): a number below 2^53, or a bigint within a 64-bit whole number. */
  readonly amount: bigint | number;
  readonly from: Id;
  readonly to: Id;
}

/** An entry with no move: an act that moves nothing is no entry. */
export class EntryEmpty extends Error {
  constructor() {
    super("an entry names no move: give at least one");
    this.name = "EntryEmpty";
  }
}

/** An amount the body cannot hold exactly: a number that is not a whole number below 2^53, or a bigint beyond a 64-bit whole number. */
export class MoveAmountUnwritable extends Error {
  constructor(readonly currency: string, why: string) {
    super(`the amount of the move in ${currency} cannot be written: ${why}`);
    this.name = "MoveAmountUnwritable";
  }
}

function wholeOf(currency: string, given: bigint | number): bigint {
  const whole = exactWhole(given);
  if (whole === null) {
    throw new MoveAmountUnwritable(currency, NUMBER_NOT_EXACT);
  }
  if (whole < I64_LEAST || whole > I64_MOST) {
    throw new MoveAmountUnwritable(currency, "it is beyond a 64-bit whole number");
  }
  return whole;
}

/**
 * The content of an act that moves `moves`: every move applied, or none; its operation is Transfer. Each currency is turned to the measure the
 * project's naming gives it (`measureOf`), so the act is a signed command: an ask that moves value carries a custom key (the claim's id), which
 * the body form of an act cannot carry (the engine refuses a body that moves value, JG414).
 */
export function entryContent(reason: string, project: Id, moves: readonly Move[]): Content {
  if (moves.length === 0) {
    throw new EntryEmpty();
  }
  const transfers = moves.map((move): Transfer => ({ measure: measureOf(project, move.currency), amount: wholeOf(move.currency, move.amount), from: move.from, to: move.to }));
  return { ...emptyContent(reason), transfers };
}

/** The holdings of a unit's read: the answer's `holdings`, each balance the exact whole number it is. */
export function holdingsOf(answer: Held): readonly Holding[] {
  return new Fields("a unit's read", answer).list("holdings").map((each) => holdingOf(each));
}

/** Where the key signs, and the environment's signer: read once, on the first call that needs them. */
interface Home {
  readonly place: KeyPlace;
  readonly environment: Signer;
}

/** The ledger of a developer's environment: moves of value by currency name, and what an account holds. */
export class Ledger {
  readonly #front: Front;
  readonly #base: string;
  readonly #coldStartMs: number | undefined;
  readonly #key: SecretKey;
  #home: Promise<Home> | null = null;

  constructor(options: SregOptions) {
    this.#key = typeof options.secretKey === "string" ? SecretKey.parse(options.secretKey) : options.secretKey;
    this.#base = options.url.endsWith("/") ? options.url.slice(0, -1) : options.url;
    this.#front = new Front(options.url, options.coldStartMs);
    this.#coldStartMs = options.coldStartMs;
  }

  /** Moves `moves` in one act: every move is applied, or the engine refuses the act whole with the code of the first it refuses. With `why.idempotencyKey`, the signed claim carries it as its custom key. */
  async transfer(moves: readonly Move[], why: Why = {}): Promise<Applied> {
    const reason = why.reason === undefined ? `moves value in ${moves.length} move${moves.length === 1 ? "" : "s"}` : why.reason;
    const { place, environment } = await this.#homed();
    return this.#front.act(environment.place.organization, signCommand(environment, entryContent(reason, place.project.wall, moves), why));
  }

  #homed(): Promise<Home> {
    if (this.#home === null) {
      const asking = this.#ask();
      this.#home = asking;
      asking.catch(() => {
        this.#home = null;
      });
    }
    return this.#home;
  }

  async #ask(): Promise<Home> {
    const key = this.#key;
    const place = await this.#front.place(key.signer(key.wall, issueId(), issueId()), key);
    if (place.environmentWall === null) {
      throw new EnvironmentWallNotFounded(place.environment);
    }
    return { place, environment: key.signer(place.environmentWall.wall, place.environmentWall.agent, issueId()) };
  }

  /** What `unit` holds in each currency it has held value in, by the unit's read (`POST /v1/walls/{wall}/units/{unit}/named`). */
  async holdings(unit: Id): Promise<readonly Holding[]> {
    const { place, environment } = await this.#homed();
    const wall = environment.place.organization;
    const route = routes.namedUnit;
    const target = pathOf(route, { wall, unit });
    const body: NamedReadRequest = { project: place.project.wall, names: [], proof: proofBody(environment.proof(lookedHash(unit, []))) };
    const init: RequestInit = { method: route.method, redirect: "manual", headers: { [HEADER.contentType]: JSON_MEDIA }, body: JSON.stringify(body) };
    const reply = await fetchWithWake(`${this.#base}${target}`, init, route.method, target, true, this.#coldStartMs);
    const answer = answerHeld(route.method, target, reply.status, reply.text);
    if (reply.status !== STATUS.ok) {
      throw refusalOf({ status: reply.status, fields: new Fields(`${route.method} ${target}`, answer) });
    }
    return holdingsOf(answer);
  }

  /** What `unit` holds in `currency`, or null when it never held value in it. */
  async balance(unit: Id, currency: string): Promise<bigint | null> {
    const { place } = await this.#homed();
    const measure = measureOf(place.project.wall, currency);
    const found = (await this.holdings(unit)).find((each) => each.measure === measure);
    return found === undefined ? null : found.balance;
  }
}

/** The ledger of the front at `options.url`, signing with `options.secretKey`. */
export function ledger(options: SregOptions): Ledger {
  return new Ledger(options);
}
