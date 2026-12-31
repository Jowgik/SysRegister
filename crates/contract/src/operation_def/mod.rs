//! The operation atom in the definitions file (design.md 4.1: "An operation has typed parameters, a required grant, and an expansion
//! into operations of the level below"; founder, 2026-11-27: "ai coding agents must be able to build app based on our sdks"). The
//! file's fields are the fields of the engine's own door, `unit::operations::Operation::declared`: its parameters, the grant it needs,
//! its expansion of steps and the attributes its steps may state. `OperationFile` reads them into typed values, every alternative an
//! enum matched with no catch-all arm, and `compile` hands them to that door, so the body is made by the engine's crate and held to the
//! same checks as the same body made in Rust. A fact is named as in every other kind of the file and turned to its attribute id by the
//! project's one naming (`names`). Every refusal is a `Refused` with the line of the text and the field it names.
//!
//! A transfer step is `{"transfer": {"from": <account parameter>, "to": <account parameter>, "currency": <currency name>, "amount":
//! <amount parameter>}}` (founder, 2026-12-01: "yes. transfer is an act, no?"); the engine's own door makes it (`Bound::path`) with the
//! currency's measure from `Names::measure`.
//!
//! A step that joins units into a node that stands is `{"join_into": {"node": <unit parameter of the node's membership kind>, "first":
//! <unit>, "others": [<unit>]}}` (ADR 0020), made by `Bound::join_into`. The step names no kind: the parameter's type is its one source,
//! held to a membership kind across the file's kinds by `definitions::node_parameters`.
//!
//! A parameter may be optional (`{"name": ..., "type": ..., "optional": true}`) or a list (`{"name": ..., "list": [{"name": ..., "type":
//! ...}]}`); a step may be guarded (`{"when": {"parameter": ..., "step": <step>}}`), repeated (`{"each": {"list": ..., "steps": [<step>]}}`)
//! or call another operation kind (`{"call": {"operation": ..., "arguments": {<parameter>: <source>}}}`), as ADR 0018 declares them.
//!
//! Time guards are the file's `guards`, each a rule in the one rule grammar, judged before the timed act runs; the step name of a value move
//! is `transfer` and a grant only of moves is written `transfer`. Left out, because no document says its form: the call's expansion of a
//! job.

mod compiling;
pub mod operation_file;

pub use operation_file::{AttributeFile, BindFile, FieldFile, GrantWord, OperationFile, ParameterFile, StepWord, TypeWord};
