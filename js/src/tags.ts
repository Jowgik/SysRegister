// The hash tags more than one module seeds a leaf with. A tag one module alone uses stays in that module. Internal: index.ts does not export it.

/** Every signed read of the front (crates/front/src/wire.rs `Asked`). */
export const READ_TAG = "jowgik.front.read.1";

/** A command's hash, the founding command's among them (crates/engine/src/command.rs `Command::hash`). */
export const COMMAND_TAG = "jowgik.command.hash.1";
