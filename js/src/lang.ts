// What the package exports of definitions written in the developer's language: the definer (define.ts) and the typed client (typed.ts).
// The fact builders are `fact.text`, `fact.amount` and so on, because `amount`, `time` and `decimal` are already the by-name values' names.

export {
  defineKinds,
  Definitions,
  fact,
  Kind,
  kind,
  LimitNotWritable,
  membershipKind,
  operationKind,
  triggerKind,
  transactionKind,
} from "./define.js";
export type {
  AnyKind,
  CountWord,
  EffectWord,
  MembershipCount,
  MembershipRules,
  MembershipSpec,
  OperationAttribute,
  OperationBind,
  OperationGrant,
  OperationSpec,
  TriggerSpec,
  TransactionSpec,
  ValueSpec,
} from "./define.js";
export type { ByName, ByNameKind, ChangeFacts, StartFacts } from "./typed.js";
export { FactNotOfKind, FactValueNotOfType, typed, Typed, TypedKind } from "./typed.js";
