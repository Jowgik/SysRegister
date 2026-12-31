//! How the declarations' rows are written and read back (design.md section 6, step 5: the declarations are the wall writer's;
//! the writer reads them once into its memory, `crate::declared`). The tables, their columns and the statements that create them are the store's
//! (`store::declaration`), which names no declaration; the row types are here, so each row's mapping to its cells is here.

mod ends;
mod fact;
mod measure;
