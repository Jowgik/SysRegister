// The acts a deploy's answer asks the developer to sign (crates/front/src/deploy.rs; ADR 0005 section 5). The front holds no developer's
// secret, so a deploy is a reconciliation the SDK drives: each call carries the file's text and the acts signed so far, which the front applies
// in order, and its answer (answers.ts `DeployAnswer`) says what was applied, what the engine refused, which kinds wait for the sealer and
// which acts are left to sign. A step is one of five acts, matched in full. The one act a deploy signs that no step asks for moves the end of
// a deprecated kind, which the developer alone decides.

import { Step } from "./answers.js";
import { carriedFacts } from "./carried.js";
import { Signer } from "./claim.js";
import { emptyContent, signCommand, SignedCommand } from "./command.js";
import { Defined, declarationOf, factNameOf } from "./definitions.js";
import { Id } from "./id.js";
import { AskedEnd, endFacts } from "./kind_end.js";

/** A step names an attribute the definitions the deploy was asked of do not declare: send the steps with the file they were asked of. */
export class StepAttributeUnknown extends Error {
  constructor(readonly attribute: Id) {
    super(`a deploy step asks to declare the attribute ${attribute}, which the definitions do not declare`);
    this.name = "StepAttributeUnknown";
  }
}

/** A step is for a wall that is neither the project nor the wall the deploy moves: it is not signed. */
export class StepWallForeign extends Error {
  constructor(readonly wall: Id) {
    super(`a deploy step is for the wall ${wall}, which is neither the project nor the wall the deploy moves`);
    this.name = "StepWallForeign";
  }
}

/** The act a step asks for, signed by `signer`, which signs for the step's wall (`StepAnswer::command`). */
export function stepCommand(step: Step, signer: Signer, defined: Defined): SignedCommand {
  const why = { reason: step.reason };
  const content = emptyContent(step.reason);
  switch (step.case) {
    case "declare_facts":
      return signCommand(signer, {
        ...content,
        declarations: step.attributes.map((attribute) => {
          const declaration = declarationOf(defined, attribute);
          if (declaration !== null) {
            const name = factNameOf(defined, attribute);
            return { case: "fact" as const, declaration: name === null ? declaration : { ...declaration, name } };
          }
          const measure = defined.measures.find((each) => each.measure === attribute);
          if (measure === undefined) {
            throw new StepAttributeUnknown(attribute);
          }
          return { case: "measure" as const, measure: measure.measure };
        }),
      }, why);
    case "declare_kind":
      return signCommand(signer, { ...content, actionFacts: carriedFacts({ case: "declared" }, { project: step.project, kind: step.kind, version: step.version, class: step.class, body: step.body }) }, why);
    case "move":
      return signCommand(signer, { ...content, actionFacts: carriedFacts({ case: "moved", declaring: step.declaring }, { project: step.project, kind: step.kind, version: step.version, class: step.class, body: step.body }) }, why);
    case "deprecate":
      return signCommand(signer, { ...content, actionFacts: endFacts(step.kind, { case: "deprecated" }) }, why);
    case "keep":
      return signCommand(signer, { ...content, actionFacts: endFacts(step.kind, { case: "kept" }) }, why);
  }
}

/** The act that moves the end of a deprecated kind to `end.at`, signed by `signer`, the wall's, for `reason`, the deploy's. */
export function endCommand(end: AskedEnd, signer: Signer, reason: string): SignedCommand {
  return signCommand(signer, { ...emptyContent(reason), actionFacts: endFacts(end.kind, { case: "ends_at", at: end.at }) }, { reason });
}
